use crate::a::active_worker::ActiveWorker;
use std::ops::Drop;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl Drop for ActiveWorker<'_> {
    fn drop(&mut self) {
        self.count.fetch_sub(1, SeqCst);
    }
}
