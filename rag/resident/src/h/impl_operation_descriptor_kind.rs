use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;

impl OperationDescriptor {
    pub(crate) fn kind(&self) -> OperationKind {
        self.kind
    }
}
