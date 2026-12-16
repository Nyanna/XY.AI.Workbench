use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::g::index_store::IndexStore;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resident_error::ResidentError;
use crate::a::save_outcome::SaveOutcome;
use crate::a::stamp::Stamp;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::r::impl_resident_index_tree::c::impl_ingest_batches_push::a::entry_id_for::entry_id_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_meta::sample_meta;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_vector::sample_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use std::fs::remove_dir_all;
use std::mem::drop;

#[test]
fn save_without_changes_has_nothing_to_do() {
    let dir = scratch_dirScratchDir("store-unchanged");
    let descriptor = e5_descriptor();
    let store = IndexStore::open(&dir, "docs", &descriptor).unwrap();
    assert_eq!(store.save().unwrap(), SaveOutcome::Unchanged);
    assert!(! dir.join("docs.parquet").exists());
    let meta = sample_meta();
    let vector = sample_vector(descriptor.storage_dtype, descriptor.dimension);
    let id = entry_id_for("docs", &meta.path, meta.chunk);
    store.upsert(id, &vector, &meta).unwrap();
    assert!(matches!(store.save().unwrap(), SaveOutcome::Written { .. }));
    assert_eq!(store.save().unwrap(), SaveOutcome::Unchanged);
    drop(store);
    let reopened = IndexStore::open(&dir, "docs", &descriptor).unwrap();
    assert_eq!(reopened.save().unwrap(), SaveOutcome::Unchanged);
    drop(reopened);
    remove_dir_all(&dir).unwrap();
}
