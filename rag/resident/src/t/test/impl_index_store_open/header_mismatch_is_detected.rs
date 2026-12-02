use crate::t::entry_id_for::entry_id_for;
use crate::t::index_store::IndexStore;
use crate::t::resident_error::ResidentError;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::sample_meta::sample_meta;
use crate::t::resident_fixtures::sample_vector::sample_vector;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use std::fs;
#[test]
fn header_mismatch_is_detected() {
    let dir = scratch_dir("store-header-mismatch");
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
            Err(ResidentError::Index(message)) => {
                assert!(message.contains("docs"), "{message}")
            }
            Err(e) => panic!("unexpected error {e:?}"),
            Ok(_) => panic!("header mismatch was not detected"),
        }
    }
    assert!(IndexStore::open(& dir, "docs", & descriptor).is_ok());
    fs::remove_dir_all(&dir).unwrap();
}
