use crate::f::operation_params::OperationParams;
use std::option::Option;

impl OperationParams {
    pub(crate) fn top_k(&self) -> Option<usize> {
        self.top_k
    }
}
