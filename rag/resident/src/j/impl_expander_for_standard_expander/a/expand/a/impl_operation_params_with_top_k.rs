use crate::f::operation_params::OperationParams;
use std::option::Option::Some;

impl OperationParams {
    pub(crate) fn with_top_k(mut self, k: usize) -> Self {
        self.top_k = Some(k);
        self
    }
}
