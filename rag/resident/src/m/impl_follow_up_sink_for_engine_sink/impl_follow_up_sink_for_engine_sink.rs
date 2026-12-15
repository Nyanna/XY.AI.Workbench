use crate::b::batch_info::BatchInfo;
use crate::g::chain_input::ChainInput;
use crate::j::engine_payload::EnginePayload;
use crate::l::engine_sink::EngineSink;
use crate::l::engine_step::EngineStep;
use crate::a::follow_up_sink::FollowUpSink;
use crate::c::notification_topology::NotificationTopology;
use crate::h::op_meta::OpMeta;
use crate::g::operation_node::OperationNode;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::h::planned_step::PlannedStep;
use crate::k::planner::Planner;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::a::step_report::StepReport;
use crate::k::step_sink::StepSink;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::a::task_params::TaskParams;
use crate::c::ticket::Ticket;
use log::debug;
use log::warn;
use std::clone::Clone;
use std::convert::From;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;

impl<D, T, E, V, R, OE> FollowUpSink<OpMeta, EnginePayload<D, E>>
for EngineSink<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Clone + Send + Sync + 'static,
    V: From<EngineStep<D, E>> + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    fn submit(&self, placement: Option<OpMeta>, mut payload: EnginePayload<D, E>) {
        if payload.context().is_cancelled() {
            payload.abort();
            return;
        }
        let (Some(me), Some(planner)) = (self.me.upgrade(), self.planner.upgrade()) else {
            debug!("engine sink: engine gone, follow-up step dropped");
            return;
        };
        let mut meta = match placement {
            Some(meta) => meta,
            None => {
                let node = payload.node();
                let task_id = node.task_id();
                let priority = node.task().params().priority;
                let next = payload.rest().first().map(|s| s.node.operation());
                let placed = planner
                    .place_step(task_id, priority, node.operation(), next);
                match placed {
                    Ok(meta) => meta,
                    Err(e) => {
                        warn!(
                            "engine sink: step of task {task_id} not placeable: {e}"
                        );
                        let error = (self.plan_error)(&e);
                        payload.fail(error, || self.withdraw(task_id));
                        return;
                    }
                }
            }
        };
        if let Some(probe) = &self.batch_probe {
            meta.batch = probe(&payload);
        }
        let Some(queue) = self.queues[queue_slot(meta.queue)].upgrade() else {
            debug!("engine sink: queue gone, follow-up step dropped");
            return;
        };
        let sink: Arc<StepSink<D, E>> = me;
        queue.push(meta, V::from(EngineStep { step: payload, sink }));
        self.topology.notify_push();
    }
}

fn queue_slot(kind: QueueKind) -> usize {
    match kind {
        Cpu => 0,
        Gpu => 1,
        Shared => 2,
    }
}
