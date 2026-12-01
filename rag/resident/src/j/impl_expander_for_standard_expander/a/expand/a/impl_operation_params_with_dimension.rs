use crate::f::operation_params::OperationParams;
use std::option::Option::Some;

impl OperationParams {
    pub(crate) fn with_dimension(mut self, dim: usize) -> Self {
        self.dimension = Some(dim);
        self
    }
}
