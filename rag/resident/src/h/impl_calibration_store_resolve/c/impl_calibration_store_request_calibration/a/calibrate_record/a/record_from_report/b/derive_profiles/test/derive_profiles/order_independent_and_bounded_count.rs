use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::default_merge_threshold::DEFAULT_MERGE_THRESHOLD;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::measurement::Measurement;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_error::ProfileError;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::derive_profiles;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::tests::m_::m;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn order_independent_and_bounded_count() {
    let mut ms: Vec<Measurement> = (0..50)
        .map(|i| m(&format!("p{i}"), 1.0 + i as f64 * 3.0, 1.0 / (1.0 + i as f64)))
        .collect();
    let a = derive_profiles(&ms, DEFAULT_MERGE_THRESHOLD).unwrap();
    ms.reverse();
    let b = derive_profiles(&ms, DEFAULT_MERGE_THRESHOLD).unwrap();
    assert_eq!(a, b);
    assert!(a.len() <= 11 && !a.is_empty());
    assert!(a.windows(2).all(|w| w[0].position <= w[1].position));
    assert!(a.iter().all(|p| (0.0..=1.0).contains(&p.position)));
}
