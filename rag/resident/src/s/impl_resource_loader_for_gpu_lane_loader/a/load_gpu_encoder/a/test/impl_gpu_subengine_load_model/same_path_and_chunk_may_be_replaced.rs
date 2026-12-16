use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::resident_error::ResidentError;
use crate::a::stamp::Stamp;
use crate::e::check_entry_owner::check_entry_owner;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_meta::sample_meta;
use std::clone::Clone;

#[test]
fn same_path_and_chunk_may_be_replaced() {
    let index = ReferenceIndex::new(DTypeD::F16);
    let stored = sample_meta();
    let meta = stored.encode();
    index
        .write(
            EntryId(1),
            PayloadRef {
                vector: &[0, 0],
                meta: &meta,
            },
        )
        .unwrap();
    let mut update = stored.clone();
    update.byte_end += 10;
    assert!(check_entry_owner(& index, EntryId(1), & update).is_ok());
}
