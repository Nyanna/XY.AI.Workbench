use std::sync::RwLock;
use std::sync::RwLockReadGuard;

pub(crate) fn readGpu<T>(l: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    l.read().unwrap_or_else(|poisoned| poisoned.into_inner())
}
