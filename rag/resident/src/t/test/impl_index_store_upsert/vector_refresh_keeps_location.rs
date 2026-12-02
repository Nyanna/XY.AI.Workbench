use crate::a::payload_ref::PayloadRef;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::entry_id_for::entry_id_for;
use crate::t::index_store::IndexStore;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::sample_meta::sample_meta;
use crate::t::resident_fixtures::sample_vector::sample_vector;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use std::fs;

#[test]
fn vector_refresh_keeps_location() {
    let dir = scratch_dir("store-vector-refresh");
    let descriptor = e5_descriptor();
    let meta = sample_meta();
    let id = entry_id_for("docs", &meta.path, meta.chunk);
    let first = sample_vector(descriptor.storage_dtype, descriptor.dimension);
    let mut second = first.clone();
    second.reverse();
    {
        let store = IndexStore::open(&dir, "docs", &descriptor).unwrap();
        store.upsert(id, &first, &meta).unwrap();
        store.save().unwrap();
    }
    {
        let store = IndexStore::open(&dir, "docs", &descriptor).unwrap();
        store.index().write(id, PayloadRef { vector: &second, meta: &[] }).unwrap();
        store.save().unwrap();
    }
    let store = IndexStore::open(&dir, "docs", &descriptor).unwrap();
    let payload = store.index().read(id);
    assert_eq!(&*payload.vector, second.as_slice());
    assert_eq!(ChunkMeta::decode(&payload.meta), Ok(meta));
    drop(store);
    fs::remove_dir_all(&dir).unwrap();
}
