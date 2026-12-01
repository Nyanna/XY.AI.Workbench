use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;

/// Epoch counter with parking support. Bumping never blocks unless a waiter exists.
pub(crate) struct NotifierQueue {
    pub(crate) epoch: AtomicU64,
    pub(crate) waiters: AtomicUsize,
    pub(crate) lock: Mutex<()>,
    pub(crate) cv: Condvar,
}
