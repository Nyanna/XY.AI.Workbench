use crate::c::model_descriptor::ModelDescriptor;
use crate::a::target_calibration::TargetCalibration;
use crate::g::run_calibration::run_calibration::tests::model_calibration::modelCalibration;
use std::convert::Into;

pub(crate) fn target() -> TargetCalibration {
    TargetCalibration {
        subengine: "gpu".into(),
        model_id: modelCalibration().model_id,
    }
}
