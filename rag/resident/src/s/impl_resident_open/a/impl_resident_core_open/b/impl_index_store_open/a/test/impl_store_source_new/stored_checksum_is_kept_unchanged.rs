use crate::b::entry_data::EntryData;
use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use crate::a::shared_bytes::SharedBytes;
use crate::d::snapshot::Snapshot;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::a::source_ref::SourceRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::saver::saver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::snapshot_fn::snapshot;
use arrow::array::Array;
use arrow::array::UInt64Array;
use std::clone::Clone;
use std::fs;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::Some;

#[test]
fn stored_checksum_is_kept_unchanged() {
    let dir = TempDirIndex::new("checksum");
    let mut snap = snapshot([1], 1);
    snap.entries[0].data = EntryData::from_stored(
        snap.entries[0].data.vector.clone(),
        snap.entries[0].data.source.clone(),
        0xdead_beef,
    );
    let source = MockSource::with(Some(snap));
    let saver = saver(&dir, source, 8);
    saver.save().unwrap();
    let file = fs::File::open(saver.path()).unwrap();
    let builder = parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder::try_new(
            file,
        )
        .unwrap();
    let batch = builder.build().unwrap().next().unwrap().unwrap();
    let column = batch
        .column_by_name("checksum")
        .unwrap()
        .as_any()
        .downcast_ref::<UInt64Array>()
        .unwrap();
    assert_eq!(column.value(0), 0xdead_beef);
}
