use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::h::planned_operation::PlannedOperation;
use crate::e::resource_requirements::ResourceRequirements;

impl HasResourceRequirements for PlannedOperation {
    fn resource_requirements(&self) -> &ResourceRequirements {
        self.resource()
    }
}
