use crate::g::chain_input::ChainInput;
use crate::g::operation_node::OperationNode;
use crate::f::step_output::StepOutput;

pub(crate) type ChainNode<O, D, E> = OperationNode<O, ChainInput, StepOutput, D, E>;
