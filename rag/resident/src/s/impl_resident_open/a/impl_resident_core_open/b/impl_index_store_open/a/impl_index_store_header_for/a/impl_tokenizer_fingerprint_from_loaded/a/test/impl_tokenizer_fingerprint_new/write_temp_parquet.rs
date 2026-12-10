#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::temp_file_parquet::temp_fileParquet;
use std::path::PathBuf;

pub(crate) fn write_tempParquet(name: &str, bytes: &[u8]) -> PathBuf {
    let path = temp_fileParquet(name);
    std::fs::write(&path, bytes).unwrap();
    path
}
