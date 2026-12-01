use crate::f::measure::Measure;
use crate::g::measure_backend::MeasureBackend;
#[cfg(test)]
use crate::h::impl_measure_backend_new::tests::script_calibration::ScriptCalibration;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn backendCalibrationAdapter(script: &Arc<ScriptCalibration>) -> MeasureBackend {
    let measure: Arc<dyn Measure> = script.clone();
    MeasureBackend::new(measure)
}
