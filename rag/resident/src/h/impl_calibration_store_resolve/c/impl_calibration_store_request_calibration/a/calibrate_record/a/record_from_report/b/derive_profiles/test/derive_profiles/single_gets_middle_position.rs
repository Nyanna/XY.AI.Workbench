use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::default_merge_threshold::DEFAULT_MERGE_THRESHOLD;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::measurement::Measurement;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_error::ProfileError;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::derive_profiles;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::tests::m_::m;
use std::ops::Index;

#[test]
fn single_gets_middle_position() {
    let r = derive_profiles(&[m("a", 1.0, 0.1)], DEFAULT_MERGE_THRESHOLD).unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].position, Precision::new(128));
}
