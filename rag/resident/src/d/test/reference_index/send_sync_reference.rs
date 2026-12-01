use crate::d::reference_index::ReferenceIndex;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn send_syncReference() {
    fn check<T: Send + Sync>() {}
    check::<ReferenceIndex>();
}
