#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_worker_loop_new::tests::log_worker::LogWorker;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) struct ScriptedExpand {
    pub(crate) log: LogWorker,
    pub(crate) remaining: usize,
    pub(crate) calls: Arc<AtomicUsize>,
}
