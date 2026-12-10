#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::context_type::Context;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_task_step::TestTaskStep;
use std::sync::Arc;

pub(crate) struct FixtureStep {
    pub(crate) task: TestTaskStep,
    pub(crate) context: Arc<Context>,
}
