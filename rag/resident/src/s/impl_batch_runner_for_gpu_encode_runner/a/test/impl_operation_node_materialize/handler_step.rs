use crate::g::continuation_handler::ContinuationHandler;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_step::NodeStep;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_task_step::TestTaskStep;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn handlerStep<F>(f: F) -> ContinuationHandler<TestOpStep, u32, String, String, String>
where
    F: Fn(&String, &TestTaskStep) -> Vec<NodeStep> + Send + Sync + 'static,
{
    Arc::new(f)
}
