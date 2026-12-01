use crate::g::table_swap::TableSwap;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn table_swap_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<TableSwap>();
}
