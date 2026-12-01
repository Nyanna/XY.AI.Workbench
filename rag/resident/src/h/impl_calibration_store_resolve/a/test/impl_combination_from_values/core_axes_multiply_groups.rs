use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::f::calibration_report::CalibrationReport;
use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::mock_backend_calibration::MockBackendCalibration;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::name::Name;
use crate::d::report_entry::ReportEntry;
use crate::a::stage_calibration::StageCalibration;
use crate::a::target_calibration::TargetCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::caps_calibration::capsCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::combo_calibration::comboCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::config_calibration::configCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::model_calibration::modelCalibration;
use crate::c::operands::operands;
use crate::g::run_calibration::run_calibration::run_calibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::target::target;
use std::cmp::PartialEq;
use std::iter::Iterator;

#[test]
fn core_axes_multiply_groups() {
    let c = capsCalibration().with(crate::c::operands::operands(), "fp32").with(crate::c::operands::operands(), "fp16");
    let b = MockBackendCalibration::new(vec![]);
    let r = run_calibration(target(), &c, &modelCalibration(), &b, &configCalibration()).unwrap();
    assert_eq!(r.product_size, 4);
    let axis_entries = r.entries.iter().filter(|e| e.stage == StageCalibration::Axis).count();
    assert_eq!(axis_entries, 4);
    let _ = comboCalibration(&[]);
}
