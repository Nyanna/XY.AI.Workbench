use crate::f::operation_params::OperationParams;
use crate::e::resource_requirements::ResourceRequirements;

impl OperationParams {
    pub(crate) fn with_requirements(mut self, requirements: ResourceRequirements) -> Self {
        self.requirements = requirements;
        self
    }
}
