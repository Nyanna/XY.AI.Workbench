use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;

impl PlannedOperation {
    pub(crate) fn kind(&self) -> OperationKind {
        self.descriptor.kind()
    }
}
