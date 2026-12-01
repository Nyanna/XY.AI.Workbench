use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;

impl OpMeta {
    pub(crate) fn kind(&self) -> OperationKind {
        self.descriptor.kind()
    }
}
