use crate::g::operation_descriptor::OperationDescriptor;
use crate::h::planned_operation::PlannedOperation;

impl PlannedOperation {
    pub(crate) fn descriptor(&self) -> &OperationDescriptor {
        &self.descriptor
    }
}
