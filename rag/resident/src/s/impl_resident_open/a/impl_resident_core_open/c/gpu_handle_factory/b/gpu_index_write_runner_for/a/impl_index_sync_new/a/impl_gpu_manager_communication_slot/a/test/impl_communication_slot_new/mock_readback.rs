#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::log_communication::LogCommunication;
use std::collections::BTreeSet;
use std::sync::Mutex;

pub(crate) struct MockReadback {
    pub(crate) log: LogCommunication,
    pub(crate) failing: Mutex<BTreeSet<u64>>,
}
