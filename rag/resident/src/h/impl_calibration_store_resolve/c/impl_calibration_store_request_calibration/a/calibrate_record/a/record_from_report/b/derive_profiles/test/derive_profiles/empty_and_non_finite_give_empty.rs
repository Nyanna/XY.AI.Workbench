use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::default_merge_threshold::DEFAULT_MERGE_THRESHOLD;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::measurement::Measurement;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_error::ProfileError;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::derive_profiles;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::tests::m_::m;

#[test]
fn empty_and_non_finite_give_empty() {
    assert!(derive_profiles(&[], DEFAULT_MERGE_THRESHOLD).unwrap().is_empty());
    let ms = [m("a", f64::NAN, 0.1), m("b", -1.0, 0.1), m("c", 0.0, 0.1)];
    assert!(derive_profiles(&ms, DEFAULT_MERGE_THRESHOLD).unwrap().is_empty());
}
