use crate::b::batch_info::BatchInfo;
use crate::k::batch_probe::BatchProbe;
use crate::g::chain_input::ChainInput;
use crate::l::engine_sink::EngineSink;
use crate::c::notification_topology::NotificationTopology;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::d::plan_error_fn::PlanErrorFn;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::l::planner_handle::PlannerHandle;
use crate::m::proc::Proc;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option;
use std::sync::Arc;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;

impl<D, T, E, V, R, OE> EngineSink<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    pub(crate) fn new(
        planner: &Arc<Planner<D, T, E, V>>,
        processor: &Proc<D, T, E, V, R, OE>,
        topology: &Arc<NotificationTopology>,
        plan_error: &PlanErrorFn<E>,
        batch_probe: &Option<BatchProbe<D, E>>,
    ) -> Arc<Self> {
        let weak = |kind| Arc::downgrade(processor.ops_queue_arc(kind));
        Arc::new_cyclic(|me| Self {
            me: me.clone(),
            planner: Arc::downgrade(planner),
            queues: [
                weak(Cpu),
                weak(Gpu),
                weak(Shared),
            ],
            topology: Arc::clone(topology),
            plan_error: Arc::clone(plan_error),
            batch_probe: batch_probe.clone(),
        })
    }
}
