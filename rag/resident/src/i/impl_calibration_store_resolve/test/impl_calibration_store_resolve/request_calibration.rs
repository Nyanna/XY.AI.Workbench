use crate::c::calibration_config::CalibrationConfig;
use crate::e::calibration_request::CalibrationRequest;
use crate::c::capability_set::CapabilitySet;
use crate::a::d_type_d::DTypeD;
use crate::a::fingerprint::Fingerprint;
use crate::c::model_descriptor::ModelDescriptor;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::caps_calibration_store::capsCalibrationStore;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::fingerprint_calibration::fingerprintCalibration;
use std::default::Default;
use std::sync::Arc;
use std::time::Duration;

pub(crate) fn requestCalibration(engine: &str, backend: TestBackend) -> CalibrationRequest {
    CalibrationRequest {
        fingerprint: fingerprintCalibration(engine),
        capabilities: capsCalibrationStore(),
        model: ModelDescriptor::e5_small_repo_default(DTypeD::F32),
        backend: Arc::new(backend),
        config: CalibrationConfig {
            backoff: Duration::ZERO,
            ..CalibrationConfig::default()
        },
    }
}
