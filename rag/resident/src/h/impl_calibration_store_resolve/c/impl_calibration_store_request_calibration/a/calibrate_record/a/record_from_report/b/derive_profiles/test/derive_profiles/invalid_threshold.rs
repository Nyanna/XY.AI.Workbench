use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::measurement::Measurement;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_error::ProfileError;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::derive_profiles;
use std::result::Result::Err;

#[test]
fn invalid_threshold() {
    for t in [f64::NAN, f64::INFINITY, -0.1] {
        assert!(matches!(derive_profiles(&[], t), Err(ProfileError::InvalidThreshold(_))));
    }
    assert!(derive_profiles(&[], 0.0).unwrap().is_empty());
}
