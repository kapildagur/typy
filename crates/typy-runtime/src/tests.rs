//! What the tests of the runtime share: a lock every test that touches the runtime's
//! state holds, as the runtime is built for one thread (ADR-0014) and the tests run on
//! several.

use std::sync::{Mutex, MutexGuard};

static STATE: Mutex<()> = Mutex::new(());

/// Returns the lock of the runtime's state, also after a test that held it failed.
pub(crate) fn serial() -> MutexGuard<'static, ()> {
    STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
