use std::sync::atomic::Ordering::Relaxed;
use crate::c::subscriber::Subscriber;

impl Subscriber {
    pub(crate) fn dropped(&self) -> u64 {
        self.dropped.load(Relaxed)
    }
}
