use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::g::chain_input::ChainInput;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::node_chain::NodeChain;
use crate::g::operation_node::OperationNode;
use crate::f::step_output::StepOutput;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;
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
