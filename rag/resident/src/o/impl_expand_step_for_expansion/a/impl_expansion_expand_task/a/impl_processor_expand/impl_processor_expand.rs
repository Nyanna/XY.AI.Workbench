use crate::a::expand_error_processor::ExpandErrorProcessor;
use crate::b::planned_op::PlannedOp;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use crate::c::ticket::Ticket;
use crate::a::expand_error_processor::ExpandErrorProcessor::Planner;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl<D, T, E, O, V, R, OE, PL> Processor<D, T, E, O, V, R, OE, PL>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    O: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static,
    PL: TaskPlanner<D, T, E, O, V>, {
    pub(crate) fn expand(
        &self,
        task: &Task<D, T, E>,
    ) -> Result<Vec<(QueueKind, Ticket<O, V, R, OE>)>, ExpandErrorProcessor<PL::Error>> {
        let ops = self.planner.expand(task).map_err(Planner)?;
        let mut tickets = Vec::with_capacity(ops.len());
        for op in ops {
            let ticket = self.ops_queue(op.kind).push(op.meta, op.values);
            tickets.push((op.kind, ticket));
        }
        Ok(tickets)
    }
}
