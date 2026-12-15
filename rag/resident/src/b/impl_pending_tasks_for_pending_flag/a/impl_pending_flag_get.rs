use crate::a::pending_flag::PendingFlag;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl PendingFlag {
    pub(crate) fn get(&self) -> bool {
        self.0.load(SeqCst)
    }
}

#[cfg(test)]
#[path = "test/impl_pending_flag_get.rs"]
mod tests;
