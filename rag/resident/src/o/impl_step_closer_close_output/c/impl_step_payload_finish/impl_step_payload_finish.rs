use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use crate::a::follow_up_sink::FollowUpSink;
use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
use crate::o::impl_step_closer_close_output::b::step_error::StepError;
use crate::i::step_payload::StepPayload;
use crate::a::step_report::StepReport;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::o::impl_step_closer_close_output::b::step_error::StepError::Advance;
use crate::o::impl_step_closer_close_output::b::step_error::StepError::OutputAlreadySet;
use log::debug;
use std::clone::Clone;
use std::convert::From;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::marker::Sized;
use std::mem::take;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;

impl<M, O, I, T: Clone, D, E> StepPayload<M, O, I, T, D, E> {
    /// Stores the result of a successfully executed step and continues the chain.
    pub(crate) fn finish<S>(&mut self, output: T, sink: &S) -> Result<StepReport, StepError>
    where
        S: FollowUpSink<M, StepPayload<M, O, I, T, D, E>> + ?Sized,
    {
        if self.context.is_cancelled() {
            self.rest.clear();
            let task_finished = self.context.complete_operation();
            debug!("task {}: step result discarded, task cancelled", self.context.id());
            return Ok(StepReport {
                follow_ups: 0,
                task_finished,
                discarded: true,
            });
        }
        if self.node.set_output(output).is_err() {
            return Err(OutputAlreadySet);
        }
        let extra = self.node.advance().map_err(Advance)?;
        let mut rest = take(&mut self.rest).into_iter();
        let next = rest.next();
        let has_next = next.is_some();
        let follow_ups = extra.len() + usize::from(has_next);
        self.context.register_follow_ups(follow_ups);
        // A successor can finish as soon as the sink publishes it.
        let task_finished = self.context.complete_operation();
        if let Some(next) = next {
            let remaining: Vec<_> = rest.collect();
            sink.submit(
                Some(next.placement),
                StepPayload::new(next.node, Arc::clone(&self.context), remaining),
            );
        }
        let extra_count = extra.len();
        for (index, mut node) in extra.into_iter().enumerate() {
            node.set_ends_chain(!has_next && index + 1 == extra_count);
            sink.submit(
                None,
                StepPayload::new(node, Arc::clone(&self.context), Vec::new()),
            );
        }
        Ok(StepReport {
            follow_ups,
            task_finished,
            discarded: false,
        })
    }
}
