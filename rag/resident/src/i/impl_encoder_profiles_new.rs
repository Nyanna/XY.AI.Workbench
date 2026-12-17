use crate::a::d_type_d::DTypeD;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::a::fixture_shapes::FIXTURE_SHAPES;
use crate::a::fingerprint::Fingerprint;
use crate::a::max_deviation::MAX_DEVIATION;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::g::resource_calibration::ResourceCalibration;
use crate::d::model_revision::model_revision;
use crate::d::supports_fp32_encoder::supports_fp32_encoder;
use crate::e::supports_gpu_encoder::supports_gpu_encoder;
use std::path::PathBuf;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl EncoderProfiles {
    pub(crate) fn new(
        directory: PathBuf,
        mut fingerprint: Fingerprint,
        model: Arc<ModelDescriptor>,
        fp16: bool,
    ) -> Result<Self, String> {
        fingerprint.model_revision = model_revision(&model)?;
        let identity = fingerprint.execution;
        fingerprint.execution = format!(
            "resident-encoder-v1;{identity};fp16={fp16};dim={};max_seq={};pool={:?};norm={:?};storage={:?};shapes={FIXTURE_SHAPES:?};l2={MAX_DEVIATION}",
            model.dimension, model.max_seq_len, model.pooling, model.normalization, model
            .storage_dtype,
        );
        let supports: fn(&PrecisionProfile) -> bool = if fp16 {
            supports_gpu_encoder
        } else {
            supports_fp32_encoder
        };
        Ok(Self {
            cache: ResourceCalibration::new(directory, fingerprint, false, supports),
            model,
            fp16,
            selector: ProfileSelector::new(),
        })
    }
}
