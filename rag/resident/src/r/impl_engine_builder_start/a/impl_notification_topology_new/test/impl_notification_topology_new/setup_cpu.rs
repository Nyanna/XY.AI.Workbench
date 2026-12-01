use crate::c::model_descriptor::ModelDescriptor;
use crate::k::impl_cpu_subengine_register_model::a::model_setup::ModelSetup;
use crate::b::normalization_params::NormalizationParams;
use std::default::Default;
use std::option::Option::None;
use std::sync::Arc;

pub(crate) fn setupCpu(descriptor: ModelDescriptor) -> ModelSetup {
    ModelSetup {
        descriptor: Arc::new(descriptor),
        normalization: NormalizationParams::default(),
        external_normalizer: None,
    }
}
