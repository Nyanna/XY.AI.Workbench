use crate::a::stage_calibration::StageCalibration::Full;
use crate::a::stage_calibration::StageCalibration::Verification;
use crate::e::calibration_record::CalibrationRecord;
use crate::f::calibration_report::CalibrationReport;
use crate::c::combination::Combination;
use crate::a::fingerprint::Fingerprint;
use crate::d::front_point::FrontPoint;
use crate::b::outcome::Outcome;
use crate::b::persist_error::PersistError;
use crate::d::report_entry::ReportEntry;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::comb::comb;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::entry_calibration::entryCalibration;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::fingerprint_calibration::fingerprintCalibration;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::front::front;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::measured_calibration::measuredCalibration;
use crate::h::calibrate_record::a::record_from_report::record_from_report::record_from_report;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::report::report;

#[test]
fn report_conversion_flags_unstable_in_verification_and_full() {
    for stage in [Verification, Full] {
        let e = vec![entryCalibration(stage, comb(& [("a", "1")]), measuredCalibration(false))];
        assert!(
            record_from_report(fingerprintCalibration("1"), & report(e, front())).unwrap().unstable
        );
    }
    let e = vec![entryCalibration(Full, comb(& [("a", "1")]), measuredCalibration(true))];
    assert!(
        ! record_from_report(fingerprintCalibration("1"), & report(e, front())).unwrap().unstable
    );
}
