use std::sync::PoisonError;
use std::sync::RwLock;
use std::sync::RwLockReadGuard;

pub(crate) fn readPlanner<T>(l: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    l.read().unwrap_or_else(PoisonError::into_inner)
}
