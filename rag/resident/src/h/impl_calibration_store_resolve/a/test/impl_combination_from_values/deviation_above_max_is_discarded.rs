use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::f::calibration_report::CalibrationReport;
use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::a::counters::Counters;
use crate::a::discard_reason::DiscardReason;
use crate::d::front_point::FrontPoint;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::mock_backend_calibration::MockBackendCalibration;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::outcome::Outcome;
use crate::d::report_entry::ReportEntry;
use crate::e::summary_calibration::SummaryCalibration;
use crate::a::target_calibration::TargetCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::bt_::bt;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::caps_calibration::capsCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::config_calibration::configCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::model_calibration::modelCalibration;
use crate::g::run_calibration::run_calibration::run_calibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::target::target;
use std::ops::Index;

#[test]
fn deviation_above_max_is_discarded() {
    let b = MockBackendCalibration::new(
        vec![(bt("1", "16"), 0.5, 200), (bt("8", "16"), 0.01, 100)],
    );
    let cfg = CalibrationConfig {
        full_product: true,
        ..configCalibration()
    };
    let r = run_calibration(target(), &capsCalibration(), &modelCalibration(), &b, &cfg).unwrap();
    assert_eq!(r.entries[0].outcome, Outcome::Discarded(DiscardReason::ExceedsMax));
    assert_eq!(r.counters.discarded, 1);
    assert_eq!(r.summary.front.len(), 1);
}
