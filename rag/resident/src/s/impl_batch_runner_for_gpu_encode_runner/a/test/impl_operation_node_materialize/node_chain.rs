use crate::i::start_chain::a::chain_node::ChainNode;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
use std::string::String;

pub(crate) type NodeChain = ChainNode<TestOpChain, String, String>;
