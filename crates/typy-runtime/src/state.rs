//! The runtime's state, which plain statics hold, as programs run on one thread until 1.0
//! (ADR-0014).

#![allow(
    unsafe_code,
    reason = "a static of one thread is reached without a lock"
)]

use core::cell::UnsafeCell;

/// A value of the runtime's state, built in its static as `Global(UnsafeCell::new(...))`.
pub(crate) struct Global<T>(pub(crate) UnsafeCell<T>);

// SAFETY: programs run on one thread until 1.0 (ADR-0014), and the tests that touch the
// runtime's state hold one lock, so no two threads reach it at once.
unsafe impl<T> Sync for Global<T> {}

impl<T> Global<T> {
    /// Returns the state.
    #[allow(
        clippy::mut_from_ref,
        reason = "one thread reaches the state, one caller at a time"
    )]
    pub(crate) fn get(&self) -> &mut T {
        // SAFETY: one thread reaches the state at a time, and no caller keeps the
        // reference across another call of `get`.
        unsafe { &mut *self.0.get() }
    }
}
