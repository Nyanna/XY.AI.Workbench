use crate::a::operation_kind::OperationKind;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
use crate::a::operation_kind::OperationKind::Embedding;

impl TestOpOperation {
    pub(crate) fn new(kind: ResourceKind) -> Self {
        Self::with_kinds(Embedding, kind)
    }
}
