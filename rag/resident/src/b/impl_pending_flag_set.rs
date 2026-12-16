use crate::a::pending_flag::PendingFlag;
use std::sync::atomic::Ordering;

impl PendingFlag {
    pub(crate) fn set(&self, waiting: bool) {
        self.0.store(waiting, Ordering::SeqCst);
    }
}
