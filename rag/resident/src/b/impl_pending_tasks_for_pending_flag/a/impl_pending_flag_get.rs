use crate::a::pending_flag::PendingFlag;
use std::sync::atomic::Ordering;

impl PendingFlag {
    pub(crate) fn get(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
#[path = "test/impl_pending_flag_get.rs"]
mod tests;
