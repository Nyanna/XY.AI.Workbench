use crate::a::entry_id::EntryId;
use crate::n::impl_gpu_manager_write_back::a::mirror_item::MirrorItem;
use crate::b::slot_ref::SlotRef;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::vector_fixture::vectorFixture;
use std::option::Option;

pub(crate) fn item(id: u64, tokens: usize, seed: f32, placed: Option<SlotRef>) -> MirrorItem {
    MirrorItem { id: EntryId(id), vector: vectorFixture(tokens, seed), meta: b"m".to_vec(), placed }
}
