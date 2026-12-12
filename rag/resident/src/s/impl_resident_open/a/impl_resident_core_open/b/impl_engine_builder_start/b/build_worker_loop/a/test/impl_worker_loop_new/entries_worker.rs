#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::log_worker::LogWorker;
use std::clone::Clone;
use std::string::String;
use std::vec::Vec;

pub(crate) fn entriesWorker(log: &LogWorker) -> Vec<String> {
    log.lock().unwrap().clone()
}
