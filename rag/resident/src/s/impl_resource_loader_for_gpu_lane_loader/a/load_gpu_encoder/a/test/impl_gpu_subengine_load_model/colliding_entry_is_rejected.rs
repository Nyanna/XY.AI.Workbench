use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::g::index_store::IndexStore;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resident_error::ResidentError;
use crate::a::stamp::Stamp;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::r::impl_resident_index_tree::c::impl_ingest_batches_push::a::entry_id_for::entry_id_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_meta::sample_meta;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_vector::sample_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use std::clone::Clone;
use std::convert::Into;
use std::fs::remove_dir_all;
use std::mem::drop;
use std::result::Result::Err;

#[test]
fn colliding_entry_is_rejected() {
    let dir = scratch_dirScratchDir("store-collision");
    let descriptor = e5_descriptor();
    let store = IndexStore::open(&dir, "docs", &descriptor).unwrap();
    let meta = sample_meta();
    let id = entry_id_for("docs", &meta.path, meta.chunk);
    let vector = sample_vector(descriptor.storage_dtype, descriptor.dimension);
    store.upsert(id, &vector, &meta).unwrap();
    let mut other = meta.clone();
    other.path = "elsewhere.rs".into();
    assert!(matches!(store.upsert(id, &vector, &other), Err(ResidentError::Index(_))));
    let mut moved = meta.clone();
    moved.byte_start += 1;
    assert!(store.upsert(id, &vector, &moved).is_ok());
    assert!(!dir.join("docs.parquet").exists());
    drop(store);
    remove_dir_all(&dir).unwrap();
}
