use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::slot_bytes_communication::SLOT_BYTESCommunication;
use std::string::String;

pub(crate) fn read_event(addr: u64) -> String {
    format!("read {:#x} {}", addr, SLOT_BYTESCommunication)
}
