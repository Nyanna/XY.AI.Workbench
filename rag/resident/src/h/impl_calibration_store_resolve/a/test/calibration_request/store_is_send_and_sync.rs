use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn store_is_send_and_sync() {
    fn check<T: Send + Sync>() {}
    check::<CalibrationStore>();
    check::<CalibrationRequest>();
}
