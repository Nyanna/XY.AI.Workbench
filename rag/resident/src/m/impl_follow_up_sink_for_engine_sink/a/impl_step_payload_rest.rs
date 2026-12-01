use crate::h::planned_step::PlannedStep;
use crate::i::step_payload::StepPayload;
use std::clone::Clone;

impl<M, O, I, T, D, E> StepPayload<M, O, I, T, D, E> {
    /// `rest()[0]` is the next step.
    pub(crate) fn rest(&self) -> &[PlannedStep<M, O, I, T, D, E>] {
        &self.rest
    }
}
