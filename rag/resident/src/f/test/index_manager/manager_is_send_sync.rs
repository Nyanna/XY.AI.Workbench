use crate::f::index_manager::IndexManager;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn manager_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<IndexManager>();
}
