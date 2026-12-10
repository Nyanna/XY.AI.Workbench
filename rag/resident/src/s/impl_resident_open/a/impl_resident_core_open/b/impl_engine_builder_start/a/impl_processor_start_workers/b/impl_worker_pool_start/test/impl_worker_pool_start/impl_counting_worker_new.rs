#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::counting_worker::CountingWorker;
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
