use crate::e::entry_store::EntryStore;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn entry_store_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<EntryStore>();
}
