use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::reference_index::ReferenceIndex;
use crate::a::resident_error::ResidentError;
use crate::e::check_entry_owner::check_entry_owner;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_meta::sample_meta;

#[test]
fn absent_entry_is_free() {
    let index = ReferenceIndex::new(DTypeD::F16);
    assert!(check_entry_owner(& index, EntryId(1), & sample_meta()).is_ok());
}
