use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::measurement::Measurement;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_error::ProfileError;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::derive_profiles;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::tests::m_::m;

#[test]
fn zero_threshold_merges_nothing() {
    let ms = [m("a", 1.0, 0.9), m("b", 1.001, 0.5), m("c", 1.002, 0.1)];
    let r = derive_profiles(&ms, 0.0).unwrap();
    assert_eq!(r.len(), 3);
}
