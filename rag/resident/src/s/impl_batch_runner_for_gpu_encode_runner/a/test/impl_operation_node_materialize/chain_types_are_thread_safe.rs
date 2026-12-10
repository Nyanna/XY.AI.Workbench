use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::a::chain_node::ChainNode;
use crate::h::collector_chain::CollectorChain;
use crate::g::operation_node::OperationNode;
use crate::f::step_output::StepOutput;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::string::String;

#[test]
fn chain_types_are_thread_safe() {
    fn check<T: Send + Sync>() {}
    fn check_clone<T: Send + Sync + Clone>() {}
    check_clone::<CollectorChain>();
    check_clone::<ChainKind>();
    check_clone::<StepOutput>();
    check::<ChainNode<TestOpChain, String, String>>();
}
