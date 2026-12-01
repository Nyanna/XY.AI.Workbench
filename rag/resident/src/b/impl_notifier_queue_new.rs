use crate::a::notifier_queue::NotifierQueue;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;

impl NotifierQueue {
    pub(crate) fn new() -> Self {
        NotifierQueue {
            epoch: AtomicU64::new(0),
            waiters: AtomicUsize::new(0),
            lock: Mutex::new(()),
            cv: Condvar::new(),
        }
    }
}
