use crate::b::complete_error::CompleteError;
use crate::a::expand_error_processor::ExpandErrorProcessor;
use crate::n::expansion::Expansion;
use crate::c::notification_topology::NotificationTopology;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::l::planner_handle::PlannerHandle;
use crate::i::processor::Processor;
use crate::a::queue_kind::QueueKind;
use crate::f::task::Task;
use crate::a::task_state::TaskState;
use crate::c::ticket::Ticket;
use log::warn;
use std::cmp::PartialEq;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::expand_error_processor::ExpandErrorProcessor::Planner;
use crate::a::task_state::TaskState::Claimed;

impl<D, T, E, V, R, OE> Expansion<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    pub(crate) fn expand_task(&self, task: &Task<D, T, E>) {
        if matches!(task.state(), TaskState::Completed | TaskState::Cancelled) {
            return;
        }
        let Some(processor) = self.processor.upgrade() else {
            return;
        };
        match processor.expand(task) {
            Ok(tickets) => {
                drop(tickets);
                self.topology.notify_push();
            }
            Err(Planner(e)) => {
                warn!("task expansion failed: {e}");
                if task.state() == Claimed {
                    let _ = task.complete(Err((self.plan_error)(&e)));
                } else {
                    task.cancel();
                }
            }
        }
    }
}
