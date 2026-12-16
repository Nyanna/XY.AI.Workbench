use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::g::index_store::IndexStore;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resident_error::ResidentError;
use crate::r::impl_resident_search::a::search_hit::SearchHit;
use crate::a::stamp::Stamp;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::file_chunk::file_chunk;
use crate::r::impl_resident_search::b::resolve_search_hits::resolve_search_hits::resolve_search_hits;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_vector::sample_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use std::convert::AsRef;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;
use std::fs::write;
use std::mem::drop;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

#[test]
fn resolves_the_location_and_counts_entries_deleted_since_scoring() {
    let root = scratch_dirScratchDir("resolve-hits");
    create_dir_all(root.join("nested")).unwrap();
    let rel_path = "nested/a.txt";
    let path = root.join(rel_path);
    write(&path, "first\ngrün\nthird\n").unwrap();
    let meta = file_chunk(&root, rel_path, 6, 6 + "grün\n".len() as u64);
    let descriptor = e5_descriptor();
    let store = IndexStore::open(&root, "docs", &descriptor).unwrap();
    let index = store.index();
    let vector = sample_vector(descriptor.storage_dtype, descriptor.dimension);
    let live = EntryId(1);
    let deleted = EntryId(2);
    store.upsert(live, &vector, &meta).unwrap();
    store.upsert(deleted, &vector, &meta).unwrap();
    let ranked = vec![
        HitResult { id: deleted, score: 0.9, stale: false },
        HitResult { id: live, score: 0.5, stale: true },
    ];
    assert!(index.delete(deleted).unwrap().is_some());

    let discarded = AtomicU64::new(0);
    let hits = resolve_search_hits(index.as_ref(), ranked, &discarded).unwrap();
    assert_eq!(discarded.load(Ordering::Relaxed), 1);
    assert_eq!(hits.len(), 1);
    let hit = &hits[0];
    assert_eq!(hit.path, path);
    assert_eq!(hit.byte_range, meta.byte_start..meta.byte_end);
    assert_eq!(hit.line_range, 2..3);
    assert_eq!(hit.chunk, 1);
    assert_eq!(hit.score, 0.5);
    assert!(hit.stale);
    assert_eq!(hit.snippet, "grün\n");
    drop(index);
    drop(store);
    remove_dir_all(root).unwrap();
}
