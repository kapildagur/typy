use super::{allocate, deallocate, live, release_pages};
use crate::tests::serial;

/// Returns whether the `size` bytes at `pointer` lie within one 64-byte cache line.
fn within_one_line(pointer: *mut u64, size: usize) -> bool {
    let address = pointer as usize;
    address / 64 == (address + size - 1) / 64
}

#[test]
fn a_small_object_takes_the_smallest_slot_that_holds_it_aligned_to_that_slot() {
    let _heap = serial();
    for (size, slot) in [(1, 16), (16, 16), (17, 32), (32, 32), (33, 64), (64, 64)] {
        let pointer = allocate(size);
        assert_eq!(pointer as usize % slot, 0, "{size} bytes");
        assert!(within_one_line(pointer, size), "{size} bytes");
        // SAFETY: the pointer is what `allocate(size)` gave.
        unsafe { deallocate(pointer, size) };
    }
}

#[test]
fn a_slot_given_back_is_the_next_one_given() {
    let _heap = serial();
    let first = allocate(24);
    // SAFETY: the pointer is what `allocate(24)` gave.
    unsafe { deallocate(first, 24) };
    let second = allocate(30);
    assert_eq!(first, second);
    // SAFETY: the pointer is what `allocate(30)` gave.
    unsafe { deallocate(second, 30) };
}

#[test]
fn a_larger_object_starts_at_a_line_and_is_freed_to_the_c_library() {
    let _heap = serial();
    let pointer = allocate(65);
    assert_eq!(pointer as usize % 64, 0);
    // SAFETY: the pointer is what `allocate(65)` gave.
    unsafe { deallocate(pointer, 65) };
}

#[test]
fn more_slots_than_a_page_holds_take_another_page_and_every_page_is_released() {
    let _heap = serial();
    let before = live();
    let pointers: Vec<*mut u64> = (0..300).map(|_| allocate(16)).collect();
    assert_eq!(live(), before + 300);
    let mut distinct = pointers.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), 300);
    for pointer in pointers {
        // SAFETY: each pointer is what `allocate(16)` gave.
        unsafe { deallocate(pointer, 16) };
    }
    assert_eq!(live(), before);
    release_pages();
    let again = allocate(16);
    assert_eq!(again as usize % 16, 0);
    // SAFETY: the pointer is what `allocate(16)` gave.
    unsafe { deallocate(again, 16) };
}

#[test]
#[should_panic(expected = "MemoryError")]
fn memory_that_is_out_ends_the_program_with_memory_error() {
    let _heap = serial();
    let _ = allocate(usize::MAX / 4);
}

#[test]
fn each_allocation_is_counted_at_the_memory_it_takes_and_the_peak_is_kept() {
    let _heap = serial();
    let before = super::counts();
    let small = allocate(20);
    let large = allocate(65);
    let held = super::counts();
    // 20 bytes take a slot of 32, and 65 bytes two lines of 64.
    assert_eq!(held.allocations - before.allocations, 2);
    assert_eq!(held.heap_bytes - before.heap_bytes, 32 + 128);
    assert!(held.peak_heap_bytes >= held.heap_bytes);
    // SAFETY: each pointer is what `allocate` gave for its size.
    unsafe {
        deallocate(small, 20);
        deallocate(large, 65);
    }
    let after = super::counts();
    assert_eq!(
        (after.live, after.heap_bytes, after.peak_heap_bytes),
        (before.live, before.heap_bytes, held.peak_heap_bytes)
    );
}
