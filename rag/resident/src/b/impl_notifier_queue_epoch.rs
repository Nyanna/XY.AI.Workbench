use crate::a::notifier_queue::NotifierQueue;
use std::sync::atomic::Ordering::SeqCst;

impl NotifierQueue {
    pub(crate) fn epoch(&self) -> u64 {
        self.epoch.load(SeqCst)
    }
}
