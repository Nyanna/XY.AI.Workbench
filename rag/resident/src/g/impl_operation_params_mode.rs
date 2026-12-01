use crate::a::embedding_mode::EmbeddingMode;
use crate::f::operation_params::OperationParams;
use std::option::Option;

impl OperationParams {
    pub(crate) fn mode(&self) -> Option<EmbeddingMode> {
        self.mode
    }
}
