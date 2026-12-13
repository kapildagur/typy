//! The two variants of Arm's `pow`, which differ only in their multiply-adds, and the
//! choice between them, made as glibc's resolver makes it (ADR-0055): the fused variant
//! when the system enables the AVX state and the CPU has FMA with AVX2 or with FMA4.

#![allow(
    unsafe_code,
    reason = "the FMA instruction runs only on a CPU the choice found it on"
)]
#![allow(
    clippy::inline_always,
    reason = "each step inlines into the variant compiled for FMA, so its multiply-adds \
              are the instruction rather than calls"
)]

#[cfg(test)]
mod tests;

use core::arch::x86_64::{__cpuid_count, _mm_cvtsd_f64, _mm_fmadd_sd, _mm_set_sd, _xgetbv};
use core::sync::atomic::{AtomicU8, Ordering};

/// The arithmetic a variant of `pow` does: its `a * b + c`, and the three steps C writes
/// apart for a build with FMA and one without, as `#if __FP_FAST_FMA`.
pub(super) trait Arithmetic: Copy {
    /// Returns `a * b + c`: rounded once in the fused variant, twice in the plain one.
    fn multiply_add(self, a: f64, b: f64, c: f64) -> f64;

    /// Returns `z * inverse - 1`, exact, with the parts the plain variant splits it in.
    fn reduced(self, iz: u64, z: f64, inverse: f64) -> Reduced;

    /// Returns `t2 + a0 r^2` of the logarithm, rounded, and the two errors that rounding
    /// left: of the product, and of the sum.
    fn square(self, t2: f64, reduced: Reduced, a0: f64) -> (f64, f64, f64);

    /// Returns `y` times the logarithm `high + low` as a rounded part and the rest.
    fn product(self, y: f64, high: f64, low: f64) -> (f64, f64);
}

/// The logarithm's `z/c - 1`, and the parts of it whose square the plain variant takes
/// exactly.
#[derive(Debug, Clone, Copy)]
pub(super) struct Reduced {
    pub(super) r: f64,
    high: f64,
    low: f64,
}

/// The plain variant, as musl and glibc build `pow` without FMA.
#[derive(Debug, Clone, Copy)]
pub(super) struct Plain;

impl Arithmetic for Plain {
    #[inline(always)]
    fn multiply_add(self, a: f64, b: f64, c: f64) -> f64 {
        a * b + c
    }

    #[inline(always)]
    fn reduced(self, iz: u64, z: f64, inverse: f64) -> Reduced {
        // z in two parts whose products with the inverse, and r_high^2, are exact.
        let z_high = f64::from_bits(iz.wrapping_add(1 << 31) & u64::MAX << 32);
        let high = z_high * inverse - 1.0;
        let low = (z - z_high) * inverse;
        Reduced {
            r: high + low,
            high,
            low,
        }
    }

    #[inline(always)]
    fn square(self, t2: f64, reduced: Reduced, a0: f64) -> (f64, f64, f64) {
        let ar = a0 * reduced.r;
        let ar_high = a0 * reduced.high;
        let ar_high2 = reduced.high * ar_high;
        let high = t2 + ar_high2;
        (high, reduced.low * (ar + ar_high), t2 - high + ar_high2)
    }

    #[inline(always)]
    fn product(self, y: f64, high: f64, low: f64) -> (f64, f64) {
        // Each in two parts of 26 bits, so each product of parts is exact.
        let y_high = f64::from_bits(y.to_bits() & u64::MAX << 27);
        let l_high = f64::from_bits(high.to_bits() & u64::MAX << 27);
        let l_low = high - l_high + low;
        (y_high * l_high, (y - y_high) * l_high + y * l_low)
    }
}

/// The fused variant, as glibc builds `pow` with FMA. Only `fused` makes one, on a CPU
/// with FMA, so holding one is the proof the instruction runs.
#[derive(Debug, Clone, Copy)]
pub(super) struct Fused(());

impl Arithmetic for Fused {
    #[inline(always)]
    fn multiply_add(self, a: f64, b: f64, c: f64) -> f64 {
        // SAFETY: a `Fused` exists only on a CPU with FMA.
        unsafe { fused_multiply_add(a, b, c) }
    }

    #[inline(always)]
    fn reduced(self, _: u64, z: f64, inverse: f64) -> Reduced {
        let r = self.multiply_add(z, inverse, -1.0);
        Reduced {
            r,
            high: r,
            low: 0.0,
        }
    }

    #[inline(always)]
    fn square(self, t2: f64, reduced: Reduced, a0: f64) -> (f64, f64, f64) {
        let ar = a0 * reduced.r;
        let ar2 = reduced.r * ar;
        let high = t2 + ar2;
        (
            high,
            self.multiply_add(ar, reduced.r, -ar2),
            t2 - high + ar2,
        )
    }

    #[inline(always)]
    fn product(self, y: f64, high: f64, low: f64) -> (f64, f64) {
        let product = y * high;
        let error = self.multiply_add(y, high, -product);
        (product, self.multiply_add(y, low, error))
    }
}

/// Returns `a * b + c` rounded once, with the FMA instruction.
#[target_feature(enable = "fma")]
#[inline]
fn fused_multiply_add(a: f64, b: f64, c: f64) -> f64 {
    _mm_cvtsd_f64(_mm_fmadd_sd(_mm_set_sd(a), _mm_set_sd(b), _mm_set_sd(c)))
}

/// The features of a CPU that glibc's choice reads.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is one bit the CPU reports"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Features {
    /// FMA, AVX and the system's use of `xsave`, from leaf 1.
    pub(super) fma: bool,
    pub(super) avx: bool,
    pub(super) osxsave: bool,
    /// Whether the system saves the SSE and AVX state, from `xgetbv`.
    pub(super) avx_state: bool,
    /// AVX2, from leaf 7.
    pub(super) avx2: bool,
    /// FMA4, from leaf 0x80000001.
    pub(super) fma4: bool,
}

impl Features {
    /// Returns whether glibc takes its fused `pow` on a CPU of these features, and this
    /// runtime can run it there, with FMA.
    pub(super) fn fuse(self) -> bool {
        let avx_usable = self.avx && self.osxsave && self.avx_state;
        avx_usable && self.fma && (self.avx2 || self.fma4)
    }
}

/// Returns the features `read`, which gives the registers of a leaf and a subleaf of
/// `cpuid`, and `state`, which gives the system's register of saved states, report.
/// `state` is called only when the system uses `xsave`, as only then does it exist.
pub(super) fn features(read: &dyn Fn(u32, u32) -> [u32; 4], state: &dyn Fn() -> u64) -> Features {
    let [highest, ..] = read(0, 0);
    let [_, _, standard, _] = read(1, 0);
    let [highest_extended, ..] = read(0x8000_0000, 0);
    let bit = |register: u32, index: u32| register >> index & 1 == 1;
    let osxsave = bit(standard, 27);
    Features {
        fma: bit(standard, 12),
        avx: bit(standard, 28),
        osxsave,
        avx_state: osxsave && state() & 0b110 == 0b110,
        avx2: highest >= 7 && bit(read(7, 0)[1], 5),
        fma4: highest_extended >= 0x8000_0001 && bit(read(0x8000_0001, 0)[2], 16),
    }
}

/// Returns the registers `cpuid` gives of `leaf` and `subleaf`, eax first.
fn cpuid(leaf: u32, subleaf: u32) -> [u32; 4] {
    let registers = __cpuid_count(leaf, subleaf);
    [registers.eax, registers.ebx, registers.ecx, registers.edx]
}

/// Returns the system's register of saved states, `XCR0`.
fn saved_states() -> u64 {
    // SAFETY: `features` calls this only when the system uses `xsave`, which makes
    // `xgetbv` available.
    unsafe { xgetbv() }
}

/// Returns `XCR0`, with the `xsave` instructions.
#[target_feature(enable = "xsave")]
unsafe fn xgetbv() -> u64 {
    // SAFETY: the caller has found `xsave` in use; register 0 always exists then.
    unsafe { _xgetbv(0) }
}

/// The choice once made: 0 before it is, then 1 for plain and 2 for fused. Programs run
/// on one thread (ADR-0014); the atomic only keeps the runtime's tests sound.
static CHOICE: AtomicU8 = AtomicU8::new(0);

/// Returns the fused variant when this CPU takes it, reading its features the first
/// time.
pub(super) fn fused() -> Option<Fused> {
    let choice = match CHOICE.load(Ordering::Relaxed) {
        0 => {
            let made = 1 + u8::from(features(&cpuid, &saved_states).fuse());
            CHOICE.store(made, Ordering::Relaxed);
            made
        }
        made => made,
    };
    (choice == 2).then_some(Fused(()))
}
