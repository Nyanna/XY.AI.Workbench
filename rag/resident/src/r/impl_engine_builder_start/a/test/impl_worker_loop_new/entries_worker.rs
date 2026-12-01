#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_worker_loop_new::tests::log_worker::LogWorker;
use std::clone::Clone;
use std::string::String;
use std::vec::Vec;

pub(crate) fn entriesWorker(log: &LogWorker) -> Vec<String> {
    log.lock().unwrap().clone()
}
