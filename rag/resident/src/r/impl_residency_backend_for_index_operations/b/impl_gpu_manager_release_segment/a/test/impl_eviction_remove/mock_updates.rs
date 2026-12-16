use crate::a::entry_id::EntryId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::log_communication::LogCommunication;
use std::collections::BTreeSet;

pub(crate) struct MockUpdates {
    pub(crate) pending: BTreeSet<EntryId>,
    pub(crate) log: LogCommunication,
}
