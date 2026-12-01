use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::mock_source::MockSource;
use crate::g::impl_index_saver_save::a::save_error::SaveError;
use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
use crate::d::snapshot::Snapshot;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::a::snapshot_token::SnapshotToken;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::assert_reads_back::assert_reads_back;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::saver::saver;
use parquet::file::reader::FileReader;
use parquet::file::reader::SerializedFileReader;
use std::clone::Clone;
use std::fs;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn empty_snapshot_gives_header_only_file() {
    let dir = TempDirIndex::new("empty");
    let snap = Snapshot {
        token: SnapshotToken(3),
        max_stamp: 0,
        entries: Vec::new(),
    };
    let source = MockSource::with(Some(snap.clone()));
    let saver = saver(&dir, source.clone(), 8);
    assert_eq!(saver.save(), Ok(SaveOutcome::Written { rows : 0, row_groups : 0 }));
    assert_eq!(source.saved(), vec![3]);
    let reader = SerializedFileReader::new(fs::File::open(saver.path()).unwrap())
        .unwrap();
    assert_eq!(reader.metadata().num_row_groups(), 0);
    assert_reads_back(saver.path(), &snap);
}
