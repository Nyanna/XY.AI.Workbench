#[cfg(test)]
use crate::j::impl_cpu_manager_attach::a::impl_file_lazy_index_new::tests::counter_file::COUNTERFile;
use std::path::PathBuf;
use std::sync::atomic::Ordering;

pub(crate) fn missing_path() -> PathBuf {
    let n = COUNTERFile.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!("file_lazy_index_missing_{}_{n}.parquet", std::process::id()))
}
