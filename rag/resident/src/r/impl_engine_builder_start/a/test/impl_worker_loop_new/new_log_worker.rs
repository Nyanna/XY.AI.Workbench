#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_worker_loop_new::tests::log_worker::LogWorker;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) fn new_logWorker() -> LogWorker {
    Arc::new(Mutex::new(Vec::new()))
}
