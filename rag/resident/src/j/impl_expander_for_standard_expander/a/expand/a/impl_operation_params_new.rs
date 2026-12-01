use crate::a::embedding_mode::EmbeddingMode;
use crate::f::operation_params::OperationParams;
use crate::e::resource_requirements::ResourceRequirements;
use std::option::Option::None;

impl OperationParams {
    pub(crate) fn new(requirements: ResourceRequirements) -> Self {
        Self {
            requirements,
            mode: None,
            top_k: None,
            dimension: None,
        }
    }
}
