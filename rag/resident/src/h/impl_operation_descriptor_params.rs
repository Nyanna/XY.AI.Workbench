use crate::g::operation_descriptor::OperationDescriptor;
use crate::f::operation_params::OperationParams;

impl OperationDescriptor {
    pub(crate) fn params(&self) -> &OperationParams {
        &self.params
    }
}
