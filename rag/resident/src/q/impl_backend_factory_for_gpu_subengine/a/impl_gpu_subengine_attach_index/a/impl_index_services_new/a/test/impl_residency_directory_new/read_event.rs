#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::slot_bytes_communication::SLOT_BYTESCommunication;
use std::string::String;

pub(crate) fn read_event(addr: u64) -> String {
    format!("read {:#x} {}", addr, SLOT_BYTESCommunication)
}
