#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::log_worker::LogWorker;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) fn new_logWorker() -> LogWorker {
    Arc::new(Mutex::new(Vec::new()))
}
