#[cfg(test)]
use crate::r::impl_engine_builder_start::b::impl_worker_pool_start::impl_worker_pool_start::tests::counting_worker::CountingWorker;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;

impl CountingWorker {
    pub(crate) fn new(budget: u64) -> Arc<Self> {
        Arc::new(CountingWorker {
            calls: AtomicU64::new(0),
            budget: AtomicU64::new(budget),
            seen: Mutex::new(HashSet::new()),
        })
    }
}
