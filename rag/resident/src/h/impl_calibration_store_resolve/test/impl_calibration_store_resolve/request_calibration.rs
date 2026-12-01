use crate::c::calibration_config::CalibrationConfig;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::c::capability_set::CapabilitySet;
use crate::a::d_type::DType;
use crate::a::fingerprint::Fingerprint;
use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::caps_calibration_store::capsCalibrationStore;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::fingerprint_calibration::fingerprintCalibration;
use std::default::Default;
use std::sync::Arc;
use std::time::Duration;

pub(crate) fn requestCalibration(engine: &str, backend: TestBackend) -> CalibrationRequest {
    CalibrationRequest {
        fingerprint: fingerprintCalibration(engine),
        capabilities: capsCalibrationStore(),
        model: ModelDescriptor::e5_small_repo_default(DType::F32),
        backend: Arc::new(backend),
        config: CalibrationConfig {
            backoff: Duration::ZERO,
            ..CalibrationConfig::default()
        },
    }
}
