use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use crate::g::chain_input::ChainInput;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_chain::NodeChain;
use crate::g::operation_node::OperationNode;
use crate::f::step_output::StepOutput;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

pub(crate) fn run_chain(first: NodeChain, outputs: &[StepOutput]) -> Vec<NodeChain> {
    let mut nodes = Vec::new();
    let mut current = first;
    for output in outputs {
        current.set_output(output.clone()).unwrap();
        let mut next = current.advance().unwrap();
        nodes.push(current);
        match next.pop() {
            Some(node) => current = node,
            None => return nodes,
        }
    }
    nodes
}
