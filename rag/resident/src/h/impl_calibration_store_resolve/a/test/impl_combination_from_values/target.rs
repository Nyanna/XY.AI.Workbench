use crate::c::model_descriptor::ModelDescriptor;
use crate::a::target_calibration::TargetCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::model_calibration::modelCalibration;
use std::convert::Into;

pub(crate) fn target() -> TargetCalibration {
    TargetCalibration {
        subengine: "gpu".into(),
        model_id: modelCalibration().model_id,
    }
}
