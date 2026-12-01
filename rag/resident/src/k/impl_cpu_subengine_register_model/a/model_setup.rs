use crate::c::model_descriptor::ModelDescriptor;
use crate::b::normalization_params::NormalizationParams;
use crate::c::text_normalizer::TextNormalizer;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct ModelSetup {
    pub(crate) descriptor: Arc<ModelDescriptor>,
    pub(crate) normalization: NormalizationParams,
    pub(crate) external_normalizer: Option<Arc<dyn TextNormalizer>>,
}
