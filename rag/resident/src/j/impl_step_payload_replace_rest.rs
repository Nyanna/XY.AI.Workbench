use std::mem::replace;
use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
use crate::i::step_payload::StepPayload;
use std::clone::Clone;
use std::vec::Vec;

impl<M, O, I, T, D, E> StepPayload<M, O, I, T, D, E> {
    /// Replaces the planned rest and returns the old one; `ends_chain` becomes `rest.is_empty()`.
    /// Neither rest is registered or submitted.
    pub(crate) fn replace_rest(
        &mut self,
        rest: Vec<PlannedStep<M, O, I, T, D, E>>,
    ) -> Vec<PlannedStep<M, O, I, T, D, E>> {
        self.node.set_ends_chain(rest.is_empty());
        replace(&mut self.rest, rest)
    }
}
