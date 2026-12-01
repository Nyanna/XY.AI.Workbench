use crate::g::index_residency::IndexResidency;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn index_residency_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<IndexResidency>();
}
