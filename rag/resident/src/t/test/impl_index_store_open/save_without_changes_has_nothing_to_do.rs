use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
use crate::t::entry_id_for::entry_id_for;
use crate::t::index_store::IndexStore;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::sample_meta::sample_meta;
use crate::t::resident_fixtures::sample_vector::sample_vector;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use std::fs;
#[test]
fn save_without_changes_has_nothing_to_do() {
    let dir = scratch_dir("store-unchanged");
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
    fs::remove_dir_all(&dir).unwrap();
}
