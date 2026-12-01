use crate::a::budget_status::BudgetStatus;
use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::f::calibration_report::CalibrationReport;
use crate::c::capability_set::CapabilitySet;
use crate::d::front_point::FrontPoint;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::mock_backend_calibration::MockBackendCalibration;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::outcome::Outcome;
use crate::d::report_entry::ReportEntry;
use crate::a::skip_reason::SkipReason;
use crate::e::summary_calibration::SummaryCalibration;
use crate::a::target_calibration::TargetCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::backend_calibration::backendCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::caps_calibration::capsCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::config_calibration::configCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::model_calibration::modelCalibration;
use crate::g::run_calibration::run_calibration::run_calibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::target::target;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use std::time::Duration;

#[test]
fn zero_budget_skips_everything() {
    let cfg = CalibrationConfig {
        total_budget: Some(Duration::ZERO),
        ..configCalibration()
    };
    let r = run_calibration(target(), &capsCalibration(), &modelCalibration(), &backendCalibration(), &cfg).unwrap();
    assert!(r.budget.exhausted);
    assert!(r.summary.front.is_empty());
    assert!(
        r.entries.iter().all(| e | e.outcome == Outcome::Skipped(SkipReason::Budget))
    );
}
