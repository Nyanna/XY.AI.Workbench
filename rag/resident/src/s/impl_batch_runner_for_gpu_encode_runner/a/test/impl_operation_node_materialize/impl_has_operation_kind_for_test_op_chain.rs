use crate::b::has_operation_kind::HasOperationKind;
use crate::a::operation_kind::OperationKind;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
use crate::a::operation_kind::OperationKind::Embedding;

impl HasOperationKind for TestOpChain {
    fn operation_kind(&self) -> OperationKind {
        Embedding
    }
}
