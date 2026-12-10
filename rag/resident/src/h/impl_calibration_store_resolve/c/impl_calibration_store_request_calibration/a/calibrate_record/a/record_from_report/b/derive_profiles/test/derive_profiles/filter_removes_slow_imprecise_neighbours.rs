use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::default_merge_threshold::DEFAULT_MERGE_THRESHOLD;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::measurement::Measurement;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_error::ProfileError;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::derive_profiles;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::tests::m_::m;
use std::iter::Iterator;
use std::ops::Index;
use std::string::ToString;
use std::vec::Vec;

#[test]
fn filter_removes_slow_imprecise_neighbours() {
    let ms = [m("fast", 1.0, 0.9), m("near", 1.01, 0.5), m("slow", 100.0, 0.01)];
    let r = derive_profiles(&ms, DEFAULT_MERGE_THRESHOLD).unwrap();
    let names: Vec<_> = r
        .iter()
        .map(|p| p.config.values().next().unwrap().as_str().to_string())
        .collect();
    assert_eq!(names, vec!["near", "slow"]);
    assert_eq!(r[0].position, Precision::FASTEST);
    assert_eq!(r[1].position, Precision::MOST_PRECISE);
}
