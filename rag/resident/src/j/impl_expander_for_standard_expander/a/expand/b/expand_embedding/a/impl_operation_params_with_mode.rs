use crate::a::embedding_mode::EmbeddingMode;
use crate::f::operation_params::OperationParams;
use std::option::Option::Some;

impl OperationParams {
    pub(crate) fn with_mode(mut self, mode: EmbeddingMode) -> Self {
        self.mode = Some(mode);
        self
    }
}
