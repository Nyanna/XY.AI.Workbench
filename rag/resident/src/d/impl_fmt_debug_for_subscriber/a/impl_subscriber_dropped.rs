use crate::c::subscriber::Subscriber;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Relaxed;

impl Subscriber {
    pub(crate) fn dropped(&self) -> u64 {
        self.dropped.load(Relaxed)
    }
}
