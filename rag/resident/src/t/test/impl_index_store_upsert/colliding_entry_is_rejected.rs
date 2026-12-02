use crate::t::entry_id_for::entry_id_for;
use crate::t::index_store::IndexStore;
use crate::t::resident_error::ResidentError;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::sample_meta::sample_meta;
use crate::t::resident_fixtures::sample_vector::sample_vector;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;

#[test]
fn colliding_entry_is_rejected() {
    let dir = scratch_dir("store-collision");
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
    std::fs::remove_dir_all(&dir).unwrap();
}
