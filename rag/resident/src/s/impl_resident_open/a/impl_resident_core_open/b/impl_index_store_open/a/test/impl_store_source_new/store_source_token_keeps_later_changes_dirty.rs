use crate::e::entry_store::EntryStore;
use crate::d::snapshot::Snapshot;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::e::snapshot_source::SnapshotSource;
use crate::a::snapshot_token::SnapshotToken;
use crate::f::store_source::StoreSource;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::new_store::new_store;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::upsert::upsert;
use std::clone::Clone;

#[test]
fn store_source_token_keeps_later_changes_dirty() {
    let store = new_store();
    let source = StoreSource::new(store.clone());
    assert!(source.snapshot().is_none());
    upsert(&store, 1);
    let first = source.snapshot().unwrap();
    assert_eq!(first.entries.len(), 1);
    upsert(&store, 2);
    source.mark_saved(first.token);
    assert!(store.is_dirty());
    let second = source.snapshot().unwrap();
    assert_eq!(second.entries.len(), 2);
    assert!(second.token.0 > first.token.0);
    assert_eq!(second.max_stamp, 2);
    source.mark_saved(second.token);
    assert!(! store.is_dirty());
    assert!(source.snapshot().is_none());
}
