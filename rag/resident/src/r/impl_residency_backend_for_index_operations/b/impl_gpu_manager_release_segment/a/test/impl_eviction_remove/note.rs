use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::log_communication::LogCommunication;
use std::convert::Into;
use std::string::String;

pub(crate) fn note(log: &LogCommunication, text: impl Into<String>) {
    log.lock().unwrap().push(text.into());
}
