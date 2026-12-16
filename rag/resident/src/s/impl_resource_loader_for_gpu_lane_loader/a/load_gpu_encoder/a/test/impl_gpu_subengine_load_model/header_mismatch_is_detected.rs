use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::g::index_store::IndexStore;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::save_outcome::SaveOutcome;
use crate::a::stamp::Stamp;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::r::impl_resident_index_tree::c::impl_ingest_batches_push::a::entry_id_for::entry_id_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_meta::sample_meta;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_vector::sample_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use crate::a::resident_error::ResidentError::Index;
use std::clone::Clone;
use std::convert::Into;
use std::fs::remove_dir_all;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn header_mismatch_is_detected() {
    let dir = scratch_dirScratchDir("store-header-mismatch");
    let descriptor = e5_descriptor();
    let meta = sample_meta();
    {
        let store = IndexStore::open(&dir, "docs", &descriptor).unwrap();
        let vector = sample_vector(descriptor.storage_dtype, descriptor.dimension);
        let id = entry_id_for("docs", &meta.path, meta.chunk);
        store.upsert(id, &vector, &meta).unwrap();
        store.save().unwrap();
    }
    let mut passage = descriptor.clone();
    passage.passage_prefix = "document: ".into();
    let mut query = descriptor.clone();
    query.query_prefix = "question: ".into();
    for other in [passage, query] {
        match IndexStore::open(&dir, "docs", &other) {
            Err(Index(message)) => {
                assert!(message.contains("docs"), "{message}")
            }
            Err(e) => panic!("unexpected error {e:?}"),
            Ok(_) => panic!("header mismatch was not detected"),
        }
    }
    assert!(IndexStore::open(& dir, "docs", & descriptor).is_ok());
    remove_dir_all(&dir).unwrap();
}
