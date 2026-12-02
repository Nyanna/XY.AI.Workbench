use crate::b::normalization_params::NormalizationParams;
use crate::k::impl_cpu_subengine_register_model::a::model_setup::ModelSetup;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use std::sync::Arc;

pub(crate) fn e5_setup() -> ModelSetup {
    ModelSetup {
        descriptor: Arc::new(e5_descriptor()),
        normalization: NormalizationParams::default(),
        external_normalizer: None,
    }
}
