use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::log_communication::LogCommunication;
use std::clone::Clone;
use std::string::String;
use std::vec::Vec;

pub(crate) fn events(log: &LogCommunication) -> Vec<String> {
    log.lock().unwrap().clone()
}
