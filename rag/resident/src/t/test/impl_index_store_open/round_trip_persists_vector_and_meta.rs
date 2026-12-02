use crate::a::index_id::IndexId;
use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::decode_vector::decode_vector;
use crate::t::entry_id_for::entry_id_for;
use crate::t::index_store::IndexStore;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::sample_meta::sample_meta;
use crate::t::resident_fixtures::sample_vector::sample_vector;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use std::fs;
#[test]
fn round_trip_persists_vector_and_meta() {
    let dir = scratch_dir("store-round-trip");
    let descriptor = e5_descriptor();
    let meta = sample_meta();
    let id = entry_id_for("docs", &meta.path, meta.chunk);
    let vector = sample_vector(descriptor.storage_dtype, descriptor.dimension);
    {
        let store = IndexStore::open(&dir, "docs", &descriptor).unwrap();
        assert_eq!(store.id, IndexId("docs".into()));
        store.upsert(id, &vector, &meta).unwrap();
        assert!(matches!(store.save().unwrap(), SaveOutcome::Written { rows : 1, .. }));
    }
    assert!(dir.join("docs.parquet").is_file());
    let reopened = IndexStore::open(&dir, "docs", &descriptor).unwrap();
    let payload = reopened.index().read(id);
    assert_eq!(&* payload.vector, vector.as_slice());
    assert_eq!(ChunkMeta::decode(& payload.meta), Ok(meta));
    assert_eq!(
        decode_vector(descriptor.storage_dtype, & payload.vector).unwrap().len(),
        descriptor.dimension
    );
    drop(reopened);
    fs::remove_dir_all(&dir).unwrap();
}
