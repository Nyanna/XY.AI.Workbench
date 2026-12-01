use crate::g::operation_descriptor::OperationDescriptor;
use crate::f::operation_params::OperationParams;
use crate::e::resource_requirements::ResourceRequirements;

impl OperationDescriptor {
    pub(crate) fn requirements(&self) -> &ResourceRequirements {
        self.params.requirements()
    }
}
