use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::counter_file::COUNTERFile;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::env::temp_dir;
use std::sync::atomic::Ordering::SeqCst;

pub(crate) fn missing_path() -> PathBuf {
    let n = COUNTERFile.fetch_add(1, SeqCst);
    temp_dir().join(format!("file_lazy_index_missing_{}_{n}.parquet", std::process::id()))
}
