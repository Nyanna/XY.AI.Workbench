use crate::d::calibration_backend::CalibrationBackend;
use crate::c::calibration_config::CalibrationConfig;
use crate::c::capability_set::CapabilitySet;
use crate::a::fingerprint::Fingerprint;
use crate::c::model_descriptor::ModelDescriptor;
use std::clone::Clone;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct CalibrationRequest {
    pub(crate) fingerprint: Fingerprint,
    pub(crate) capabilities: CapabilitySet,
    pub(crate) model: ModelDescriptor,
    pub(crate) backend: Arc<dyn CalibrationBackend>,
    pub(crate) config: CalibrationConfig,
}

#[cfg(test)]
#[path = "test/calibration_request.rs"]
mod tests;
