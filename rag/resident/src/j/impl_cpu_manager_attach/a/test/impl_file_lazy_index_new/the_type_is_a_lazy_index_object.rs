use crate::f::file_lazy_index::FileLazyIndex;
use crate::b::index_header::IndexHeader;
use crate::e::index_slot::IndexSlot;
use crate::e::lazy_index::LazyIndex;
use crate::a::open_options::OpenOptions;
#[cfg(test)]
use crate::j::impl_cpu_manager_attach::a::impl_file_lazy_index_new::tests::header_file::headerFile;
#[cfg(test)]
use crate::j::impl_cpu_manager_attach::a::impl_file_lazy_index_new::tests::missing_path::missing_path;
use std::default::Default;
use std::sync::Arc;

#[test]
fn the_type_is_a_lazy_index_object() {
    let lazy: Arc<dyn LazyIndex> =
        Arc::new(FileLazyIndex::new(missing_path(), headerFile(8), OpenOptions::default(), IndexSlot::default()));
    assert!(lazy.get().is_ok());
}
