use std::sync::atomic::Ordering::SeqCst;
use crate::a::pending_flag::PendingFlag;

impl PendingFlag {
    pub(crate) fn set(&self, waiting: bool) {
        self.0.store(waiting, SeqCst);
    }
}
