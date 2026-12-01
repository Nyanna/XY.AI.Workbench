use crate::b::complete_error::CompleteError;
use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
use crate::i::step_payload::StepPayload;
use crate::a::step_report::StepReport;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::a::task_state::TaskState;
use log::debug;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::ops::FnOnce;
use std::result::Result::Err;

impl<M, O, I, T, D, E: Clone> StepPayload<M, O, I, T, D, E> {
    /// Handles a failed step. `withdraw` removes entries of the task that were already pushed and
    /// returns how many it removed (see `withdraw_pending`).
    pub(crate) fn fail<W: FnOnce() -> usize>(&mut self, error: E, withdraw: W) -> StepReport {
        if self.context.fail(error.clone())
            && self.node.task().state() == TaskState::Claimed
        {
            if let Err(e) = self.node.task().complete(Err(error)) {
                debug!(
                    "task {}: failing the task was not possible: {:?}", self.context
                    .id(), e
                );
            }
        }
        self.rest.clear();
        for _ in 0..withdraw() {
            self.context.complete_operation();
        }
        let task_finished = self.context.complete_operation();
        StepReport {
            follow_ups: 0,
            task_finished,
            discarded: false,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_step_payload_fail.rs"]
mod tests;
