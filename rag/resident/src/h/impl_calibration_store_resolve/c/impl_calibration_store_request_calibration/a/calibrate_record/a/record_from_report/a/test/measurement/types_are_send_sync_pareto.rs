use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::measurement::Measurement;
use crate::c::precision_profile::PrecisionProfile;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncPareto() {
    fn check<T: Send + Sync>() {}
    check::<Measurement>();
    check::<PrecisionProfile>();
}
