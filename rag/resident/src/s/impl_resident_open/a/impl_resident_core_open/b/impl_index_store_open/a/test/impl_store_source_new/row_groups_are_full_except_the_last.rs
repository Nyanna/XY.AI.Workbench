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
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn row_groups_are_full_except_the_last() {
    let dir = TempDirIndex::new("groups");
    let snap = snapshot(1..=10, 1);
    let source = MockSource::with(Some(snap.clone()));
    let saver = saver(&dir, source, 4);
    assert_eq!(saver.save(), Ok(SaveOutcome::Written { rows : 10, row_groups : 3 }));
    let reader = SerializedFileReader::new(fs::File::open(saver.path()).unwrap())
        .unwrap();
    let rows: Vec<i64> = (0..3)
        .map(|i| reader.metadata().row_group(i).num_rows())
        .collect();
    assert_eq!(rows, vec![4, 4, 2]);
    assert_reads_back(saver.path(), &snap);
}
