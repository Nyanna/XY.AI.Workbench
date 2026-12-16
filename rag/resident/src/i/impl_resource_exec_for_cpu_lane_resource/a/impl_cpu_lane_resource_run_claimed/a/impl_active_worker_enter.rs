use std::sync::atomic::Ordering::SeqCst;
use crate::a::active_worker::ActiveWorker;
use std::sync::atomic::AtomicUsize;

impl<'a> ActiveWorker<'a> {
    pub(crate) fn enter(count: &'a AtomicUsize) -> Self {
        count.fetch_add(1, SeqCst);
        Self { count }
    }
}
