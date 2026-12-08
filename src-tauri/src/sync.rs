//! Shared mutex helper.

use std::sync::{Mutex, MutexGuard};

/// Locks, ignoring poisoning: our guarded data stays valid after a panic elsewhere.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
