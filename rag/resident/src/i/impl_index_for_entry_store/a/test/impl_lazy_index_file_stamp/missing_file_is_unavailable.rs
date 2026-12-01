use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use crate::a::open_error::OpenError;
use crate::a::open_options::OpenOptions;
use std::default::Default;
use std::sync::Arc;

#[test]
fn missing_file_is_unavailable() {
    let f = LazyIndexFile::new(
        "/nonexistent/dir/file",
        Arc::new(MockIndexOpen::new(vec![])),
        OpenOptions::default(),
    );
    assert!(f.ensure_open().is_err());
}
