use crate::a::entry_id::EntryId;
use crate::n::impl_gpu_manager_write_back::a::mirror_item::MirrorItem;
use crate::b::slot_ref::SlotRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::vector_fixture::vectorFixture;
use std::option::Option;

pub(crate) fn item(id: u64, tokens: usize, seed: f32, placed: Option<SlotRef>) -> MirrorItem {
    MirrorItem { id: EntryId(id), vector: vectorFixture(tokens, seed), meta: b"m".to_vec(), placed }
}
