use crate::d::impl_model_descriptor_e5_small_repo_default::a::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::a::fingerprint::Fingerprint;
use crate::c::impl_fingerprint_detect::a::schema_version_calibration::SCHEMA_VERSIONCalibration;
use std::convert::Into;
use std::default::Default;

pub(crate) fn fingerprintCalibration(engine: &str) -> Fingerprint {
    Fingerprint {
        schema_version: SCHEMA_VERSIONCalibration,
        subengine: "cpu".into(),
        cpu_features: "avx2".into(),
        model_id: E5_SMALL_MODEL_ID.into(),
        engine_version: engine.into(),
        ..Fingerprint::default()
    }
}
