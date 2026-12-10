use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::model_setup::ModelSetup;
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
