use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;
use crate::e::resource_requirements::ResourceRequirements;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::option::Option;

/// An operation keeps its device-side output only if it and its successor are GPU-only and the
/// successor does not write into an index.
pub(crate) fn materialize_flag(op: &PlannedOperation, next: Option<&PlannedOperation>) -> bool {
    let Some(next) = next else {
        return true;
    };
    let both_gpu = op.resource().environment() == ExecutionEnvironment::GpuOnly
        && next.resource().environment() == ExecutionEnvironment::GpuOnly;
    !(both_gpu && next.kind() != OperationKind::IndexWrite)
}
