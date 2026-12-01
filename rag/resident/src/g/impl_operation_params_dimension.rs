use crate::f::operation_params::OperationParams;
use std::option::Option;

impl OperationParams {
    pub(crate) fn dimension(&self) -> Option<usize> {
        self.dimension
    }
}
