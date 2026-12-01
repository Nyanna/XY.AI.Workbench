use crate::i::eviction::Eviction;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn eviction_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<Eviction>();
}
