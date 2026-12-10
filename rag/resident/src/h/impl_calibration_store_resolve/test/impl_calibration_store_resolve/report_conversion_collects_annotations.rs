use crate::d::annotated::Annotated;
use crate::e::calibration_record::CalibrationRecord;
use crate::f::calibration_report::CalibrationReport;
use crate::c::combination::Combination;
use crate::a::discard_reason::DiscardReason;
use crate::a::fingerprint::Fingerprint;
use crate::d::front_point::FrontPoint;
use crate::a::name::Name;
use crate::b::outcome::Outcome;
use crate::b::persist_error::PersistError;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::d::report_entry::ReportEntry;
use crate::a::skip_reason::SkipReason;
use crate::a::stage_calibration::StageCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::comb::comb;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::entry_calibration::entryCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::fingerprint_calibration::fingerprintCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::front::front;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::measured_calibration::measuredCalibration;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::record_from_report::record_from_report;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::report::report;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::convert::Into;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn report_conversion_collects_annotations() {
    let entries = vec![
        entryCalibration(StageCalibration::Axis, comb(& [("a", "1")]), measuredCalibration(false)), entryCalibration(StageCalibration::Axis,
                                                                                                                     comb(& [("a", "2")]), Outcome::Dominated), entryCalibration(StageCalibration::Verification, comb(&
        [("a", "3")]), Outcome::Discarded(DiscardReason::Failed("x".into())),),
        entryCalibration(StageCalibration::Full, comb(& [("a", "4")]),
                         Outcome::Discarded(DiscardReason::NonFinite),), entryCalibration(StageCalibration::Full, comb(& [("a",
                                                                                                                           "5")]), Outcome::Discarded(DiscardReason::ExceedsMax),), entryCalibration(StageCalibration::Full,
                                                                                                                                                                                                     comb(& [("a", "6")]), Outcome::Discarded(DiscardReason::Other("custom"
        .into())),), entryCalibration(StageCalibration::Full, comb(& [("a", "7")]),
                                      Outcome::Skipped(SkipReason::Budget),), entryCalibration(StageCalibration::Full, comb(& [("a", "8")]),
                                                                                               Outcome::Dominated),
    ];
    let fp = fingerprintCalibration("9");
    let r = record_from_report(fp.clone(), &report(entries, front())).unwrap();
    assert_eq!(r.fingerprint, fp);
    assert!(! r.unstable, "unstable axis-stage entry must not count");
    let reasons: Vec<&str> = r.discarded.iter().map(|a| a.reason.as_str()).collect();
    assert_eq!(
        reasons, vec!["failed: x", "non-finite deviation", "exceeds max deviation",
        "custom"]
    );
    assert_eq!(r.discarded[0].combination, comb(& [("a", "3")]));
    let pruned: Vec<(&Combination, &str)> = r
        .pruned
        .iter()
        .map(|a| (&a.combination, a.reason.as_str()))
        .collect();
    assert_eq!(
        pruned, vec![(& comb(& [("a", "2")]), "dominated"), (& comb(& [("a", "8")]),
        "dominated")]
    );
    assert!(! r.profiles.is_empty());
    assert!(r.profiles.windows(2).all(| w | w[0].position <= w[1].position));
    for p in &r.profiles {
        assert!(front().iter().any(| f | * f.combination.values() == p.config));
    }
}
