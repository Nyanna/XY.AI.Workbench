use crate::a::col_vector::COL_VECTOR;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::f::index_saver::IndexSaver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use crate::d::snapshot::Snapshot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::temp_dir_index::TempDirIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::header_index_save::headerIndexSave;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::saver::saver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::snapshot_fn::snapshot;
use crate::h::impl_index_store_save::b::impl_index_saver_save::a::impl_index_saver_save_with::a::impl_index_saver_persist::a::vector_leaf_path::vector_leaf_path;
use parquet::basic::Compression;
use parquet::file::reader::FileReader;
use parquet::file::reader::SerializedFileReader;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::fs;
use std::iter::Iterator;
use std::option::Option::Some;
use std::string::String;

#[test]
fn writer_properties_are_applied() {
    let dir = TempDirIndex::new("props");
    let snap = snapshot(1..=6, 1);
    let source = MockSource::with(Some(snap.clone()));
    let saver = saver(&dir, source, 4);
    saver.save().unwrap();
    let reader = SerializedFileReader::new(fs::File::open(saver.path()).unwrap())
        .unwrap();
    let metadata = reader.metadata();
    let expected_kv = headerIndexSave().with_max_stamp(snap.max_stamp).to_kv();
    assert_eq!(expected_kv.len(), 16);
    let found = metadata.file_metadata().key_value_metadata().unwrap();
    for (key, value) in &expected_kv {
        let pair = found.iter().find(|kv| &kv.key == key).unwrap();
        assert_eq!(pair.value.as_deref(), Some(value.as_str()));
    }
    let mut seen_vector_leaf = false;
    for group in metadata.row_groups() {
        for column in group.columns() {
            assert_eq!(column.compression(), Compression::UNCOMPRESSED);
            assert!(column.column_index_offset().is_some());
            let path = column.column_path();
            if path.parts().first().map(String::as_str) == Some(COL_VECTOR) {
                seen_vector_leaf = true;
                assert!(column.dictionary_page_offset().is_none());
            }
            if path.string() == "target_file" {
                assert!(column.dictionary_page_offset().is_some());
            }
        }
    }
    assert!(seen_vector_leaf);
    assert_eq!(
        vector_leaf_path(& headerIndexSave().column_schema().unwrap()).unwrap().string(),
        "vector.list.item"
    );
}
