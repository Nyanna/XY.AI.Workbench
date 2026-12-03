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
fn unannounced_writes_keep_the_stored_location() {
    let dir = scratch_dir("pending-meta-keep");
    let store = Arc::new(IndexStore::open(&dir, "docs", &e5_descriptor()).unwrap());
    let index = PendingMetaIndex { store: Arc::clone(&store), metas: Mutex::new(HashMap::new()) };
    let (id, meta) = chunk_meta_for(1);
    let dtype = index.dtype();
    let first = encode_vector(dtype, &basis_vector(384, 0)).unwrap();
    let second = encode_vector(dtype, &basis_vector(384, 7)).unwrap();
    store.upsert(id, &first, &meta).unwrap();

    index.write(id, PayloadRef { vector: &second, meta: b"ignored" }).unwrap();

    let stored = store.index().read(id);
    assert_eq!(&stored.vector[..], &second[..]);
    assert_eq!(ChunkMeta::decode(&stored.meta), Ok(meta));
    drop(index);
    drop(store);
    let _ = fs::remove_dir_all(&dir);
}
