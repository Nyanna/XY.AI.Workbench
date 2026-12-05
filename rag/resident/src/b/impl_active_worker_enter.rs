use crate::a::active_worker::ActiveWorker;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

impl<'a> ActiveWorker<'a> {
    pub(crate) fn enter(count: &'a AtomicUsize) -> Self {
        count.fetch_add(1, Ordering::SeqCst);
        Self { count }
    }
}
