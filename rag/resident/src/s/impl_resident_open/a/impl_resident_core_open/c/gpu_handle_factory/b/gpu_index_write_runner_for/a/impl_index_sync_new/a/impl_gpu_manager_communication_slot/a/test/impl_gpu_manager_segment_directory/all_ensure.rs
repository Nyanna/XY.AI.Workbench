use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn allEnsure(count: u64) -> EntrySet {
    let wanted: Vec<u64> = (1..=count).collect();
    set(&wanted)
}
