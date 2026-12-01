use crate::a::extensions::Extensions;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn extensions_are_send_sync() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<Extensions>();
}
