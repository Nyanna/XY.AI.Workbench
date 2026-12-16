use std::sync::atomic::Ordering::SeqCst;
use crate::a::active_worker::ActiveWorker;
use std::ops::Drop;

impl Drop for ActiveWorker<'_> {
    fn drop(&mut self) {
        self.count.fetch_sub(1, SeqCst);
    }
}
