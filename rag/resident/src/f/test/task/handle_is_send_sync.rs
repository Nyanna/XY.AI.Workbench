use crate::f::task::Task;
use std::marker::Send;
use std::marker::Sync;
use std::string::String;
use std::cell::Cell;

#[test]
fn handle_is_send_sync() {
    fn check<X: Send + Sync>() {}
    check::<Task<Cell<u8>, u32, String>>();
}
