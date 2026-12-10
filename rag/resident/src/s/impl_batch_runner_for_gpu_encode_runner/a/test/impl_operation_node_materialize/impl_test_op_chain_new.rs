use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;

impl TestOpChain {
    pub(crate) fn new(index: usize) -> Self {
        Self {
            index,
            requirements: ResourceRequirements::new(
                ResourceKind::Encoder,
                ExecutionEnvironment::Any,
            ),
        }
    }
}
