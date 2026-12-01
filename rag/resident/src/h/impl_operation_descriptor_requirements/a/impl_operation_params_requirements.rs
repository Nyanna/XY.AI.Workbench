use crate::f::operation_params::OperationParams;
use crate::e::resource_requirements::ResourceRequirements;

impl OperationParams {
    pub(crate) fn requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
