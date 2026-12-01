use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::b::index_header::IndexHeader;
use crate::f::index_saver::IndexSaver;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::c::save_config::SaveConfig;
use crate::g::impl_index_saver_save::a::save_error::SaveError;
use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
use crate::a::stamp::Stamp;
use crate::f::store_source::StoreSource;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::header_index_save::headerIndexSave;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::new_store::new_store;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::open_index_save::openIndexSave;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::upsert::upsert;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Deref;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn store_source_round_trip() {
    let dir = TempDirIndex::new("store");
    let store = new_store();
    let saver = IndexSaver::new(
        SaveConfig {
            path: dir.file("index.parquet"),
            header: headerIndexSave(),
            row_group_rows: 2,
        },
        Arc::new(StoreSource::new(store.clone())),
    );
    assert_eq!(saver.save(), Ok(SaveOutcome::Unchanged));
    for id in [3, 1, 2] {
        upsert(&store, id);
    }
    assert_eq!(saver.save(), Ok(SaveOutcome::Written { rows : 3, row_groups : 2 }));
    assert!(! store.is_dirty());
    assert_eq!(saver.save(), Ok(SaveOutcome::Unchanged));
    let file = openIndexSave(saver.path());
    file.ensure_open().unwrap();
    let stamps = file.stamps().unwrap();
    let ids: Vec<u64> = stamps.iter().map(|(id, _)| id.0).collect();
    assert_eq!(ids, vec![1, 2, 3]);
    for (id, stamp) in stamps {
        assert_eq!(Some(stamp), Index::stamp(&* store, id));
    }
}
