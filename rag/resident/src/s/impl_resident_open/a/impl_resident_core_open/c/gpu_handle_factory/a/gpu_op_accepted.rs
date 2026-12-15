use crate::a::operation_kind::OperationKind;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_op_accepted::cpu_op_accepted;
use std::cmp::PartialEq;
use crate::a::operation_kind::OperationKind::Tokenization;

/// Whether the GPU resource of kind `resource` executes `op`. The resources match the CPU ones
/// except that tokenization stays on the CPU.
pub(crate) fn gpu_op_accepted(resource: ResourceKind, op: OperationKind) -> bool {
    op != Tokenization && cpu_op_accepted(resource, op)
}

#[cfg(test)]
#[path = "test/gpu_op_accepted.rs"]
mod tests;
