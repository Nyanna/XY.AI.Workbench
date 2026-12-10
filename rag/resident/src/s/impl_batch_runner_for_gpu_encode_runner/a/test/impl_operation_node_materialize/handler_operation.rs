use crate::g::continuation_handler::ContinuationHandler;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_operation::NodeOperation;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_task_operation::TestTaskOperation;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn handlerOperation<F>(f: F) -> ContinuationHandler<TestOpOperation, u32, String, String, String>
where
    F: Fn(&String, &TestTaskOperation) -> Vec<NodeOperation> + Send + Sync + 'static,
{
    Arc::new(f)
}
