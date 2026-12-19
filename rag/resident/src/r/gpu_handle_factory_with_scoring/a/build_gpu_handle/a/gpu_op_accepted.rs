use crate::a::operation_kind::OperationKind;
use crate::a::operation_kind::OperationKind::Chunking;
use crate::a::resource_kind::ResourceKind;
use crate::b::cpu_op_accepted::cpu_op_accepted;
use crate::a::operation_kind::OperationKind::Tokenization;
use std::cmp::PartialEq;
/// Whether the GPU resource of kind `resource` executes `op`. The resources match the CPU ones
/// except that tokenization stays on the CPU.
pub(crate) fn gpu_op_accepted(resource: ResourceKind, op: OperationKind) -> bool {
    !matches!(op, Tokenization | Chunking) && cpu_op_accepted(resource, op)
}
#[cfg(test)]
#[path = "test/gpu_op_accepted.rs"]
mod tests;
