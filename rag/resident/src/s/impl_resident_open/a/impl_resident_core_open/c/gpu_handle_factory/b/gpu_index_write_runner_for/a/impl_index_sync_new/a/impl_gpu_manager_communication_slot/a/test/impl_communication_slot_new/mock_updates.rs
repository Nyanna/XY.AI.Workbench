use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::log_communication::LogCommunication;
use std::collections::BTreeSet;

pub(crate) struct MockUpdates {
    pub(crate) pending: BTreeSet<EntryId>,
    pub(crate) log: LogCommunication,
}
