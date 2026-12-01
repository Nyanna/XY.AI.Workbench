use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;

impl OperationDescriptor {
    pub(crate) fn new(kind: OperationKind, params: OperationParams) -> Self {
        Self { kind, params }
    }
}
