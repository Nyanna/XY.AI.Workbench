use crate::g::staging_ring::StagingRing;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn staging_ring_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<StagingRing>();
}
