#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::seg1_base::SEG1_BASE;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::slot_bytes_communication::SLOT_BYTESCommunication;
use std::convert::From;

pub(crate) fn seg1(slot: u32) -> u64 {
    SEG1_BASE + u64::from(slot) * SLOT_BYTESCommunication
}
