use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::seg1_base::SEG1_BASE;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::slot_bytes_communication::SLOT_BYTESCommunication;
use std::convert::From;

pub(crate) fn seg1(slot: u32) -> u64 {
    SEG1_BASE + u64::from(slot) * SLOT_BYTESCommunication
}
