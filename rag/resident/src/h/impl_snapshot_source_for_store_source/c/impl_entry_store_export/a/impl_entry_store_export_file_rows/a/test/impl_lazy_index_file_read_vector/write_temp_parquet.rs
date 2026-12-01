#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::temp_file_parquet::temp_fileParquet;
use std::path::PathBuf;

pub(crate) fn write_tempParquet(name: &str, bytes: &[u8]) -> PathBuf {
    let path = temp_fileParquet(name);
    std::fs::write(&path, bytes).unwrap();
    path
}
