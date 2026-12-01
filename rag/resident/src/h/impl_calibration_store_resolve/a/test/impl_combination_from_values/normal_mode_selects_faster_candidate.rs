use crate::a::budget_status::BudgetStatus;
use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::f::calibration_report::CalibrationReport;
use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::a::counters::Counters;
use crate::d::front_point::FrontPoint;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::mock_backend_calibration::MockBackendCalibration;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::report_entry::ReportEntry;
use crate::a::stage_calibration::StageCalibration;
use crate::e::summary_calibration::SummaryCalibration;
use crate::a::target_calibration::TargetCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::backend_calibration::backendCalibration;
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
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn normal_mode_selects_faster_candidate() {
    let r = run_calibration(target(), &capsCalibration(), &modelCalibration(), &backendCalibration(), &configCalibration()).unwrap();
    assert_eq!(r.product_size, 2);
    assert_eq!(r.summary.candidate_count, 1);
    assert_eq!(r.summary.front.len(), 1);
    assert_eq!(r.summary.front[0].combination, bt("8", "16"));
    assert_eq!(r.entries.iter().filter(| e | e.stage == StageCalibration::Axis).count(), 2);
    assert_eq!(r.counters.measured, 3);
    assert_eq!(r.counters.stable, 3);
    assert!(! r.budget.exhausted);
}
