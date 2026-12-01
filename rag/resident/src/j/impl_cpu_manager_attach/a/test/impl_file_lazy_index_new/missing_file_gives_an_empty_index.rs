use crate::a::entry_id::EntryId;
use crate::f::file_lazy_index::FileLazyIndex;
use crate::d::index::Index;
use crate::b::index_header::IndexHeader;
use crate::e::index_slot::IndexSlot;
use crate::e::lazy_index::LazyIndex;
use crate::a::open_options::OpenOptions;
use crate::b::payload_index::PayloadIndex;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::j::impl_cpu_manager_attach::a::impl_file_lazy_index_new::tests::header_file::headerFile;
#[cfg(test)]
use crate::j::impl_cpu_manager_attach::a::impl_file_lazy_index_new::tests::missing_path::missing_path;
use std::default::Default;

#[test]
fn missing_file_gives_an_empty_index() {
    let lazy = FileLazyIndex::new(missing_path(), headerFile(8), OpenOptions::default(), IndexSlot::default());
    let index = lazy.get().unwrap();
    assert!(index.read(EntryId(1)).vector.is_empty());
}
