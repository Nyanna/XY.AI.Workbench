#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::seg1_base::SEG1_BASE;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::slot_bytes_communication::SLOT_BYTESCommunication;
use std::convert::From;

pub(crate) fn seg1(slot: u32) -> u64 {
    SEG1_BASE + u64::from(slot) * SLOT_BYTESCommunication
}
