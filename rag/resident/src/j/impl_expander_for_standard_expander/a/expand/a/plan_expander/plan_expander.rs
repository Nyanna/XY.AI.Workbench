use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;

pub(crate) fn planExpander(
    kind: OperationKind,
    params: OperationParams,
    config: OperationConfig,
) -> PlannedOperation {
    PlannedOperation::new(OperationDescriptor::new(kind, params), config)
}
