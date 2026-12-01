use crate::g::operation_node::OperationNode;
use crate::i::step_payload::StepPayload;
use std::clone::Clone;

impl<M, O, I, T, D, E> StepPayload<M, O, I, T, D, E> {
    pub(crate) fn node(&self) -> &OperationNode<O, I, T, D, E> {
        &self.node
    }
}
