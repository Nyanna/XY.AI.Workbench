use crate::d::lazy_index_file::LazyIndexFile;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn lazy_index_file_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<LazyIndexFile>();
}
