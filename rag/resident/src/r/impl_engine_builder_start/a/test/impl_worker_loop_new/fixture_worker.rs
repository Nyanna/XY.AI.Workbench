#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_worker_loop_new::tests::log_worker::LogWorker;
use crate::i::worker_loop::WorkerLoop;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct FixtureWorker {
    pub(crate) worker: WorkerLoop,
    pub(crate) log: LogWorker,
    pub(crate) handled: Arc<Mutex<Vec<(u64, bool)>>>,
    pub(crate) expand_calls: Arc<AtomicUsize>,
}
