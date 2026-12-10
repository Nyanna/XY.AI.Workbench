use crate::b::has_operation_kind::HasOperationKind;
use crate::a::operation_kind::OperationKind;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;

impl HasOperationKind for TestOpOperation {
    fn operation_kind(&self) -> OperationKind {
        self.kind
    }
}
