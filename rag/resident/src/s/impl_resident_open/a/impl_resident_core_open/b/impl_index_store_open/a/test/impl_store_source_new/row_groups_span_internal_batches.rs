use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use crate::d::snapshot::Snapshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::assert_reads_back::assert_reads_back;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::saver::saver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::snapshot_fn::snapshot;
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
