#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::log_worker::LogWorker;
use std::clone::Clone;
use std::string::String;
use std::vec::Vec;

pub(crate) fn entriesWorker(log: &LogWorker) -> Vec<String> {
    log.lock().unwrap().clone()
}
