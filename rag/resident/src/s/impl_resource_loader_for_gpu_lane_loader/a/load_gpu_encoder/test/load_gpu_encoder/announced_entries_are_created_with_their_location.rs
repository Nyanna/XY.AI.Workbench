use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::g::index_store::IndexStore;
use crate::a::meta_error::MetaError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::h::pending_meta_index::PendingMetaIndex;
use crate::a::resident_error::ResidentError;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::basis_vector::basis_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::chunk_meta_for::chunk_meta_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::e5_descriptor::e5_descriptor;
use crate::n::index_write_step::a::encode_vector::encode_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use std::clone::Clone;
use std::collections::HashMap;
use std::fs::remove_dir_all;
use std::mem::drop;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::Mutex;
#[test]
fn announced_entries_are_created_with_their_location() {
    let dir = scratch_dirScratchDir("pending-meta-new");
    let store = Arc::new(IndexStore::open(&dir, "docs", &e5_descriptor()).unwrap());
    let index = PendingMetaIndex {
        store: store.clone(),
        metas: Mutex::new(HashMap::new()),
    };
    let (id, meta) = chunk_meta_for(3);
    index.metas.lock().unwrap().insert(id, meta.clone());
    let vector = encode_vector(index.dtype(), &basis_vector(384, 2)).unwrap();
    let stamp = index
        .write(
            id,
            PayloadRef {
                vector: &vector,
                meta: &[],
            },
        )
        .unwrap();
    let stored = store.index().read(id);
    assert_eq!(& stored.vector[..], & vector[..]);
    assert_eq!(ChunkMeta::decode(& stored.meta), Ok(meta));
    assert_eq!(store.index().stamp(id), Some(stamp));
    assert!(index.metas.lock().unwrap().is_empty());
    drop(index);
    drop(store);
    let _ = remove_dir_all(&dir);
}
