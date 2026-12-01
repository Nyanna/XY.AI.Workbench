use crate::k::batch_probe::BatchProbe;
use crate::c::notification_topology::NotificationTopology;
use crate::h::op_meta::OpMeta;
use crate::d::plan_error_fn::PlanErrorFn;
use crate::k::planner::Planner;
use crate::d::queue::Queue;
use std::option::Option;
use std::sync::Arc;
use std::sync::Weak;

/// Sink of the reference path. Pushes follow-up steps into the operations queues of the Engine.
pub(crate) struct EngineSink<D, T, E, V, R, OE> {
    pub(crate) me: Weak<Self>,
    pub(crate) planner: Weak<Planner<D, T, E, V>>,
    pub(crate) queues: [Weak<Queue<OpMeta, V, R, OE>>; 3],
    pub(crate) topology: Arc<NotificationTopology>,
    pub(crate) plan_error: PlanErrorFn<E>,
    pub(crate) batch_probe: Option<BatchProbe<D, E>>,
}
