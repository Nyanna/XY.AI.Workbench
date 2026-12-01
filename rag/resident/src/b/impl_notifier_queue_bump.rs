use crate::a::notifier_queue::NotifierQueue;
use std::sync::atomic::Ordering::SeqCst;

impl NotifierQueue {
    pub(crate) fn bump(&self) {
        self.epoch.fetch_add(1, SeqCst);
        if self.waiters.load(SeqCst) > 0 {
            let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
            self.cv.notify_all();
        }
    }
}
