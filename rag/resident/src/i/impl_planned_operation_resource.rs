use crate::g::operation_descriptor::OperationDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::e::resource_requirements::ResourceRequirements;

impl PlannedOperation {
    pub(crate) fn resource(&self) -> &ResourceRequirements {
        self.descriptor.requirements()
    }
}
