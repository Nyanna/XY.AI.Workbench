use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::b::positions::positions;
use std::ops::Index;

#[test]
fn positions_edge_cases() {
    assert!(positions(&[], false).is_empty());
    assert_eq!(positions(&[(1.0, 1.0)], true), vec![0.5]);
    assert_eq!(positions(&[(1.0, 1.0), (1.0, 1.0), (1.0, 1.0)], false), vec![0.0, 0.5, 1.0]);
    let p = positions(&[(1.0, 1.0), (2.0, 0.5), (4.0, 0.0)], false);
    assert_eq!(p.len(), 3);
    assert_eq!(p[0], 0.0);
    assert_eq!(p[2], 1.0);
    assert!(p[0] <= p[1] && p[1] <= p[2]);
    let q = positions(&[(0.0, 1.0), (1.0, 0.0)], true);
    assert_eq!(q, vec![0.0, 1.0]);
}
