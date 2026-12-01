use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::mock_source::MockSource;
use crate::g::impl_index_saver_save::a::save_error::SaveError;
use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
use crate::d::snapshot::Snapshot;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::assert_reads_back::assert_reads_back;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::saver::saver;
#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::snapshot_fn::snapshot;
use parquet::file::reader::FileReader;
use parquet::file::reader::SerializedFileReader;
use std::clone::Clone;
use std::fs;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn row_groups_span_internal_batches() {
    let dir = TempDirIndex::new("large");
    let snap = snapshot(1..=5000, 1);
    let source = MockSource::with(Some(snap.clone()));
    let saver = saver(&dir, source, 4500);
    assert_eq!(saver.save(), Ok(SaveOutcome::Written { rows : 5000, row_groups : 2 }));
    let reader = SerializedFileReader::new(fs::File::open(saver.path()).unwrap())
        .unwrap();
    assert_eq!(reader.metadata().row_group(0).num_rows(), 4500);
    assert_eq!(reader.metadata().row_group(1).num_rows(), 500);
    assert_reads_back(saver.path(), &snap);
}
