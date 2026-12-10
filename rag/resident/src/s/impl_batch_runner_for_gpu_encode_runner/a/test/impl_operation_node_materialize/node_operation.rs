use crate::g::operation_node::OperationNode;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
use std::string::String;

pub(crate) type NodeOperation = OperationNode<TestOpOperation, u32, String, String, String>;
