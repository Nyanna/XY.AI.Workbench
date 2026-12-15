use crate::e::calibration_record::CalibrationRecord;
use crate::f::calibration_report::CalibrationReport;
use crate::a::fingerprint::Fingerprint;
use crate::d::front_point::FrontPoint;
use crate::b::persist_error::PersistError;
use crate::d::report_entry::ReportEntry;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::fingerprint_calibration::fingerprintCalibration;
use crate::h::calibrate_record::a::record_from_report::record_from_report::record_from_report;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::report::report;
use std::result::Result::Err;

#[test]
fn report_without_front_yields_no_profiles() {
    assert_eq!(
        record_from_report(fingerprintCalibration("1"), & report(vec![], vec![])),
        Err(PersistError::NoProfiles)
    );
}
