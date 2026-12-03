use crate::a::payload_ref::PayloadRef;
use crate::d::index::Index;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::encode_vector::encode_vector;
use crate::t::index_store::IndexStore;
use crate::t::pending_meta_index::PendingMetaIndex;
use crate::t::resident_fixtures::basis_vector::basis_vector;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use std::collections::HashMap;
use std::fs;
use std::sync::Arc;
use std::sync::Mutex;

#[test]
fn announced_entries_are_created_with_their_location() {
    let dir = scratch_dir("pending-meta-new");
    let store = Arc::new(IndexStore::open(&dir, "docs", &e5_descriptor()).unwrap());
    let index = PendingMetaIndex { store: Arc::clone(&store), metas: Mutex::new(HashMap::new()) };
    let (id, meta) = chunk_meta_for(3);
    index.metas.lock().unwrap().insert(id, meta.clone());
    let vector = encode_vector(index.dtype(), &basis_vector(384, 2)).unwrap();

    let stamp = index.write(id, PayloadRef { vector: &vector, meta: &[] }).unwrap();

    let stored = store.index().read(id);
    assert_eq!(&stored.vector[..], &vector[..]);
    assert_eq!(ChunkMeta::decode(&stored.meta), Ok(meta));
    assert_eq!(store.index().stamp(id), Some(stamp));
    assert!(index.metas.lock().unwrap().is_empty());
    drop(index);
    drop(store);
    let _ = fs::remove_dir_all(&dir);
}
