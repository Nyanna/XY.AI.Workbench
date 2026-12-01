use std::sync::PoisonError;
use std::sync::RwLock;
use std::sync::RwLockWriteGuard;

pub(crate) fn writePlanner<T>(l: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    l.write().unwrap_or_else(PoisonError::into_inner)
}
