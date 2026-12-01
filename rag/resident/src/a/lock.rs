use std::marker::Sized;
use std::sync::Mutex;
use std::sync::MutexGuard;

/// Locks the mutex and recovers the guard of a poisoned lock.
pub(crate) fn lock<T: ?Sized>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
#[path = "test/lock.rs"]
mod tests;
