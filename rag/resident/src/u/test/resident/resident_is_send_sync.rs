use crate::u::resident::Resident;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn resident_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<Resident>();
}
