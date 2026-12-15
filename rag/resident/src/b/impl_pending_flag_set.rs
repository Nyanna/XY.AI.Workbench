use crate::a::pending_flag::PendingFlag;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl PendingFlag {
    pub(crate) fn set(&self, waiting: bool) {
        self.0.store(waiting, SeqCst);
    }
}
