use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::e::resource_requirements::ResourceRequirements;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_step::TestOpStep;

impl TestOpStep {
    pub(crate) fn new() -> Self {
        Self {
            requirements: ResourceRequirements::new(
                Encoder,
                Any,
            ),
        }
    }
}
