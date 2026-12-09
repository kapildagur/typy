//! The memory of the runtime (ADR-0037): an object of 64 bytes or less takes a slot of
//! 16, 32 or 64 bytes from a page of 4 KiB carved into slots of one size, aligned to the
//! slot, so it lies within one cache line; a larger one comes from `aligned_alloc` at a
//! line's boundary. Each size keeps a list of its free slots, and the pages are freed when
//! the program finishes. Built with `leak-check`, and in the tests, the allocator counts
//! what it hands out, for the check of leaks (NFR-17) and the figures of the conformance
//! suite (NFR-42).

#![allow(
    unsafe_code,
    reason = "the allocator hands out and takes back raw memory"
)]
#![allow(
    clippy::cast_ptr_alignment,
    reason = "each slot is aligned to its size, 16 bytes or more, each page to 4 KiB, and a \
              larger allocation to 64 bytes, so each holds a pointer or a limb"
)]

#[cfg(test)]
mod tests;

use core::cell::UnsafeCell;
use core::ffi::c_void;
use core::ptr;

use crate::libc;
use crate::state::Global;

/// The sizes of the slots, each a power of two that divides a cache line.
const SLOTS: [usize; 3] = [16, 32, 64];

/// The size of a page of slots, and its alignment.
const PAGE: usize = 4096;

/// The boundary a larger allocation starts at: a cache line of x86-64.
const LINE: usize = 64;

/// The state of the heap: the first free slot of each size, the last page made, which
/// links to the one made before it through its first slot, and what the allocator
/// counts.
struct Heap {
    free: [*mut u8; 3],
    pages: *mut u8,
    #[cfg(any(test, feature = "leak-check"))]
    counts: Counts,
}

/// What the allocator counts when it is built with `leak-check`: the allocations not yet
/// freed, every allocation made, and the bytes taken now and at most. An allocation
/// takes its slot, or its run of cache lines, so the bytes are the memory used.
#[cfg(any(test, feature = "leak-check"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Counts {
    pub(crate) live: usize,
    pub(crate) allocations: usize,
    pub(crate) heap_bytes: usize,
    pub(crate) peak_heap_bytes: usize,
}

#[cfg(any(test, feature = "leak-check"))]
impl Counts {
    /// Counts an allocation that takes `taken` bytes.
    fn allocated(&mut self, taken: usize) {
        self.live += 1;
        self.allocations += 1;
        self.heap_bytes += taken;
        self.peak_heap_bytes = self.peak_heap_bytes.max(self.heap_bytes);
    }

    /// Counts the freeing of an allocation that took `taken` bytes.
    fn freed(&mut self, taken: usize) {
        self.live -= 1;
        self.heap_bytes -= taken;
    }
}

/// The heap of the program.
static HEAP: Global<Heap> = Global(UnsafeCell::new(Heap {
    free: [ptr::null_mut(); 3],
    pages: ptr::null_mut(),
    #[cfg(any(test, feature = "leak-check"))]
    counts: Counts {
        live: 0,
        allocations: 0,
        heap_bytes: 0,
        peak_heap_bytes: 0,
    },
}));

/// Returns the heap.
fn heap() -> &'static mut Heap {
    HEAP.get()
}

/// Returns the index of the slot size that holds `size` bytes, if one does.
fn slot_size(size: usize) -> Option<usize> {
    SLOTS.iter().position(|&slot| size <= slot)
}

/// Returns `size` bytes aligned to `alignment` from the C library, or ends the program
/// with `MemoryError` when memory is out.
fn obtain(alignment: usize, size: usize) -> *mut u8 {
    // SAFETY: the alignment is a power of two and the size a multiple of it, as C11's
    // `aligned_alloc` asks.
    let pointer = unsafe { libc::aligned_alloc(alignment, size) }.cast::<u8>();
    if pointer.is_null() {
        out_of_memory();
    }
    pointer
}

/// Returns `size` bytes for an object, aligned as ADR-0037 asks, so to 16 bytes at
/// least.
pub(crate) fn allocate(size: usize) -> *mut u64 {
    allocate_bytes(size).cast::<u64>()
}

/// Returns `size` bytes for an object, as `allocate` does, or `None` when memory is out,
/// so the caller raises `MemoryError` rather than end the program, as for a `str`
/// repeated beyond what memory holds. `size` is at most `isize::MAX` and a header.
pub(crate) fn try_allocate(size: usize) -> Option<*mut u64> {
    if slot_size(size).is_some() {
        return Some(allocate(size));
    }
    let taken = size.next_multiple_of(LINE);
    // SAFETY: the alignment is a power of two and the size a multiple of it, as C11's
    // `aligned_alloc` asks.
    let pointer = unsafe { libc::aligned_alloc(LINE, taken) }.cast::<u64>();
    if pointer.is_null() {
        return None;
    }
    #[cfg(any(test, feature = "leak-check"))]
    heap().counts.allocated(taken);
    Some(pointer)
}

/// Returns `size` bytes, aligned as ADR-0037 asks.
fn allocate_bytes(size: usize) -> *mut u8 {
    let heap = heap();
    let Some(index) = slot_size(size) else {
        let taken = size.div_ceil(LINE) * LINE;
        #[cfg(any(test, feature = "leak-check"))]
        heap.counts.allocated(taken);
        return obtain(LINE, taken);
    };
    #[cfg(any(test, feature = "leak-check"))]
    heap.counts.allocated(SLOTS[index]);
    if heap.free[index].is_null() {
        carve(heap, index);
    }
    let slot = heap.free[index];
    // SAFETY: a free slot holds the address of the next free slot.
    heap.free[index] = unsafe { slot.cast::<*mut u8>().read() };
    slot
}

/// Makes a page of slots of the size `SLOTS[index]`: its first slot links it to the page
/// made before it, and the others join the free list.
fn carve(heap: &mut Heap, index: usize) {
    let size = SLOTS[index];
    let page = obtain(PAGE, PAGE);
    // SAFETY: the page is `PAGE` bytes, aligned, and its first slot holds a pointer.
    unsafe { page.cast::<*mut u8>().write(heap.pages) };
    heap.pages = page;
    for offset in (size..PAGE).step_by(size).rev() {
        // SAFETY: each slot lies inside the page, and a slot of 16 bytes or more holds a
        // pointer, aligned as its slot is.
        unsafe {
            let slot = page.add(offset);
            slot.cast::<*mut u8>().write(heap.free[index]);
            heap.free[index] = slot;
        }
    }
}

/// Takes back the `size` bytes at `pointer`.
///
/// # Safety
///
/// `pointer` is what `allocate(size)` gave, not taken back since.
pub(crate) unsafe fn deallocate(pointer: *mut u64, size: usize) {
    let pointer = pointer.cast::<u8>();
    let heap = heap();
    let Some(index) = slot_size(size) else {
        #[cfg(any(test, feature = "leak-check"))]
        heap.counts.freed(size.div_ceil(LINE) * LINE);
        // SAFETY: a larger allocation came from `aligned_alloc`.
        unsafe { libc::free(pointer.cast::<c_void>()) };
        return;
    };
    #[cfg(any(test, feature = "leak-check"))]
    heap.counts.freed(SLOTS[index]);
    // SAFETY: the slot is the caller's to give back, and holds a pointer.
    unsafe { pointer.cast::<*mut u8>().write(heap.free[index]) };
    heap.free[index] = pointer;
}

/// Frees every page when the program finishes, and forgets the free slots.
pub(crate) fn release_pages() {
    let heap = heap();
    let mut page = heap.pages;
    while !page.is_null() {
        // SAFETY: each page's first slot holds the page made before it, and the page
        // came from `aligned_alloc`.
        unsafe {
            let before = page.cast::<*mut u8>().read();
            libc::free(page.cast::<c_void>());
            page = before;
        }
    }
    heap.pages = ptr::null_mut();
    heap.free = [ptr::null_mut(); 3];
}

/// Returns how many allocations are not yet freed.
#[cfg(any(test, feature = "leak-check"))]
pub(crate) fn live() -> usize {
    heap().counts.live
}

/// Returns what the allocator has counted since the program started.
#[cfg(any(test, feature = "leak-check"))]
pub(crate) fn counts() -> Counts {
    heap().counts
}

/// Ends the program with CPython's last line for memory that is out, as no handler can
/// catch it before 0.7 (TyIR's design, section 5.1).
#[cfg(not(test))]
fn out_of_memory() -> ! {
    let message = b"MemoryError\n";
    // SAFETY: the buffer is the message, and its length is the message's.
    unsafe {
        libc::write(2, message.as_ptr().cast::<c_void>(), message.len());
        libc::exit(1)
    }
}

/// Fails the test that runs out of memory.
#[cfg(test)]
fn out_of_memory() -> ! {
    panic!("MemoryError")
}
