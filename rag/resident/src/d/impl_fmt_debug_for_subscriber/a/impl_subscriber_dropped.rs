use crate::c::subscriber::Subscriber;
use std::sync::atomic::Ordering;

impl Subscriber {
    pub(crate) fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }
}
