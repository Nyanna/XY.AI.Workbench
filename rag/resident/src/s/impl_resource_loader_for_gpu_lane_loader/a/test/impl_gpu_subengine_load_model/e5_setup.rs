use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::model_setup::ModelSetup;
use crate::b::normalization_params::NormalizationParams;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use std::default::Default;
use std::option::Option::None;
use std::sync::Arc;

pub(crate) fn e5_setup() -> ModelSetup {
    ModelSetup {
        descriptor: Arc::new(e5_descriptor()),
        normalization: NormalizationParams::default(),
        external_normalizer: None,
    }
}
