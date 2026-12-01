use crate::f::file_lazy_index::FileLazyIndex;
use crate::b::index_header::IndexHeader;
use crate::e::index_slot::IndexSlot;
use crate::e::lazy_index::LazyIndex;
use crate::a::open_options::OpenOptions;
#[cfg(test)]
use crate::j::impl_cpu_manager_attach::a::impl_file_lazy_index_new::tests::header_file::headerFile;
#[cfg(test)]
use crate::j::impl_cpu_manager_attach::a::impl_file_lazy_index_new::tests::missing_path::missing_path;
use std::clone::Clone;
use std::default::Default;

#[test]
fn an_unreadable_file_is_an_error_and_leaves_the_slot_empty() {
    let path = missing_path();
    std::fs::write(&path, b"not a parquet file").unwrap();
    let lazy = FileLazyIndex::new(path.clone(), headerFile(8), OpenOptions::default(), IndexSlot::default());
    assert!(lazy.get().is_err());
    assert!(lazy.slot().get().is_none());
    let _ = std::fs::remove_file(path);
}
