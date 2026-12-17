use crate::a::chunk_meta::ChunkMeta;
use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::r::impl_resident_index_tree::a::index_report::IndexReport;
use crate::g::index_store::IndexStore;
use crate::a::meta_error::MetaError;
use crate::b::payload_index::PayloadIndex;
use crate::q::resident::Resident;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::b::task_options::TaskOptions;
use crate::s::impl_resident_open::impl_resident_open::tests::temp_ingest::TempIngest;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::c::impl_ingest_batches_push::a::entry_id_for::entry_id_for;
use std::borrow::ToOwned;
use std::default::Default;
use std::fs::create_dir;
use std::fs::write;
use std::ops::Deref;
use std::result::Result::Err;

#[test]
fn rejects_unknown_indexes_and_does_not_overwrite_foreign_entries() {
    let tmp = TempIngest::new();
    let root = tmp.0.join("sources");
    create_dir(&root).unwrap();
    write(root.join("0.txt"), "valid preceding write").unwrap();
    write(root.join("a.txt"), "some text").unwrap();
    let resident = Resident::open(tmp.config()).unwrap();
    assert!(
        matches!(resident.index_tree("unknown", & root, TaskOptions::default()),
        Err(ResidentError::Config(_)))
    );
    let store = &resident.core.store("docs").unwrap().store;
    let id = entry_id_for("docs", "a.txt", 0);
    let foreign = ChunkMeta {
        path: "b.txt".to_owned(),
        ..ChunkMeta::default()
    }
        .encode();
    store.upsert(id, &vec![0; resident.core.dimension * 2], &foreign).unwrap();
    let result = resident.index_tree("docs", &root, TaskOptions::default());
    let index = resident.core.store("docs").unwrap().index();
    let preceding = index.read(entry_id_for("docs", "0.txt", 0));
    assert!(! preceding.vector.is_empty());
    assert_eq!(ChunkMeta::decode(& preceding.meta).unwrap().path, "0.txt");
    assert_eq!(resident.core.plans.len(), 0);
    assert!(
        matches!(& result, Err(ResidentError::Index(message)) if message
        .contains("collision")), "{result:?}"
    );
    assert_eq!(
        &* resident.core.store("docs").unwrap().index().read(id).meta, foreign.as_slice()
    );
}
