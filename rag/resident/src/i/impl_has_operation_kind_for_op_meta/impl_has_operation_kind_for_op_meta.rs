use crate::b::has_operation_kind::HasOperationKind;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;

impl HasOperationKind for OpMeta {
    fn operation_kind(&self) -> OperationKind {
        self.kind()
    }
}
