use crate::b::has_operation_kind::HasOperationKind;
use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;

impl HasOperationKind for PlannedOperation {
    fn operation_kind(&self) -> OperationKind {
        self.kind()
    }
}
