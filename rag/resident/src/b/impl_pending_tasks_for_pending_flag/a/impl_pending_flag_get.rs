use std::sync::atomic::Ordering::SeqCst;
use crate::a::pending_flag::PendingFlag;

impl PendingFlag {
    pub(crate) fn get(&self) -> bool {
        self.0.load(SeqCst)
    }
}

#[cfg(test)]
#[path = "test/impl_pending_flag_get.rs"]
mod tests;
