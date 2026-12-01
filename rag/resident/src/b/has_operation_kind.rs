use crate::a::operation_kind::OperationKind;

/// Implemented by operations; provides the operation kind.
pub(crate) trait HasOperationKind {
    fn operation_kind(&self) -> OperationKind;
}
