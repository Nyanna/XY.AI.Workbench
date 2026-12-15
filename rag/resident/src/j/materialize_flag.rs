use crate::a::execution_environment::ExecutionEnvironment;
use crate::h::planned_operation::PlannedOperation;
use crate::e::resource_requirements::ResourceRequirements;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::option::Option;
use crate::a::execution_environment::ExecutionEnvironment::GpuOnly;

/// An operation keeps its device-side output only if it and its successor are GPU-only. A GPU-only
/// IndexWrite writes such rows into the VRAM index of its sub-engine.
pub(crate) fn materialize_flag(
    op: &PlannedOperation,
    next: Option<&PlannedOperation>,
) -> bool {
    let Some(next) = next else {
        return true;
    };
    !(op.resource().environment() == GpuOnly
        && next.resource().environment() == GpuOnly)
}
