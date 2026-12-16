use crate::f::file_lazy_index::FileLazyIndex;
use crate::b::index_header::IndexHeader;
use crate::e::index_slot::IndexSlot;
use crate::e::lazy_index::LazyIndex;
use crate::a::open_options_open::OpenOptionsOpen;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_file::headerFile;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::missing_path::missing_path;
use std::clone::Clone;
use std::default::Default;
use std::fs::remove_file;
use std::fs::write;

#[test]
fn an_unreadable_file_is_an_error_and_leaves_the_slot_empty() {
    let path = missing_path();
    write(&path, b"not a parquet file").unwrap();
    let lazy = FileLazyIndex::new(path.clone(), headerFile(8), OpenOptionsOpen::default(), IndexSlot::default());
    assert!(lazy.get().is_err());
    assert!(lazy.slot().get().is_none());
    let _ = remove_file(path);
}
