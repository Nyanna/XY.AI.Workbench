use crate::f::measure::Measure;
use std::sync::Arc;

/// Runs a calibration against a `Measure` implementation.
///
/// Window and chunk budget are fixed by the `MeasureConfig` the measurer was built with;
/// see `MeasureConfig::for_calibration`.
pub(crate) struct MeasureBackend {
    pub(crate) measure: Arc<dyn Measure>,
}
