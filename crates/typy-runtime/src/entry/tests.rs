use super::{DEFAULT_STACK, MARGIN, STACK_LIMIT, stack_limit, typy_finish, typy_start};
use crate::io::write;
use crate::tests::serial;

#[test]
fn a_program_starts_and_finishes_with_its_output_flushed_and_status_0() {
    let _state = serial();
    typy_start();
    write(b"done\n");
    assert_eq!(typy_finish(), 0);
}

#[test]
fn a_program_whose_exception_nothing_caught_finishes_with_status_1() {
    let _state = serial();
    typy_start();
    let class = crate::exception::Text::of(b"ZeroDivisionError");
    crate::exception::typy_raise(class, crate::exception::Text::of(b"division by zero"));
    crate::exception::typy_report_uncaught();
    crate::io::tests::written_error();
    assert_eq!(typy_finish(), 1);
    crate::exception::tests::forget_uncaught();
}

#[test]
fn the_figures_are_a_line_for_each_with_its_name_and_its_value_in_decimal() {
    let counts = crate::alloc::Counts {
        live: 0,
        allocations: 0,
        heap_bytes: 0,
        peak_heap_bytes: usize::MAX,
    };
    let figures = super::Figures::of(counts, 36);
    assert_eq!(
        figures.text(),
        b"allocations 0\npeak-heap-bytes 18446744073709551615\npeak-rss-kib 36\n"
    );
}

#[test]
fn the_peak_resident_memory_is_the_program_s_own() {
    // A process holds at least the pages of its code, so the figure is never 0.
    assert!(super::peak_rss_kib() > 0);
}

#[test]
fn the_peak_is_read_from_the_line_vmhwm_of_the_status() {
    let status = b"Name:\ttypy\nVmPeak:\t   9000 kB\nVmHWM:\t    132 kB\nVmRSS:\t 128 kB\n";
    assert_eq!(super::peak_in(status), 132);
    assert_eq!(super::peak_in(b"Name:\ttypy\n"), 0);
}

#[test]
fn the_stack_limit_is_the_frame_less_the_stack_s_size_and_the_margin() {
    let mib = 1 << 20;
    let here = 0x7fff_0000_0000;
    assert_eq!(
        stack_limit(here, 8 * mib),
        here - 8 * 1024 * 1024 + 64 * 1024
    );
    let unlimited = usize::try_from(DEFAULT_STACK - MARGIN).expect("a size");
    assert_eq!(stack_limit(here, u64::MAX), here - unlimited);
    assert_eq!(stack_limit(4096, 8 * mib), 0);
    assert_eq!(stack_limit(here, MARGIN / 2), here);
}

#[test]
fn starting_sets_the_stack_limit_below_this_frame() {
    let _state = serial();
    typy_start();
    let marker = 0_u8;
    let here = std::ptr::from_ref(&marker) as usize;
    let limit = STACK_LIMIT.load(std::sync::atomic::Ordering::Relaxed);
    assert!(limit > 0 && limit < here, "{limit:#x} {here:#x}");
    typy_finish();
}
