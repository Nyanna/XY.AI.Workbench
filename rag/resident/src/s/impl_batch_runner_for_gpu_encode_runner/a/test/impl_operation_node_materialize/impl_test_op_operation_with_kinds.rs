use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::operation_kind::OperationKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
use crate::a::execution_environment::ExecutionEnvironment::Any;

impl TestOpOperation {
    pub(crate) fn with_kinds(kind: OperationKind, resource: ResourceKind) -> Self {
        Self {
            kind,
            requirements: ResourceRequirements::new(resource, Any),
        }
    }
}
