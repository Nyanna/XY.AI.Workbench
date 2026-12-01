use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::log_communication::LogCommunication;
use std::collections::BTreeSet;

pub(crate) struct MockUpdates {
    pub(crate) pending: BTreeSet<EntryId>,
    pub(crate) log: LogCommunication,
}
