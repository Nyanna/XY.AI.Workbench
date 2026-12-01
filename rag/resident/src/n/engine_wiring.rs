use crate::k::batch_probe::BatchProbe;
use crate::h::expansion_control::ExpansionControl;
use crate::g::gpu_completion::GpuCompletion;
use crate::c::notification_topology::NotificationTopology;
use crate::d::plan_error_fn::PlanErrorFn;
use crate::k::planner::Planner;
use crate::m::proc::Proc;
use std::option::Option;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;

/// Handle the factories use to reach the (Engine-owned) ops queues and shared engine parts.
pub(crate) struct EngineWiring<D, T, E, V, R, OE> {
    pub(crate) processor: Arc<Proc<D, T, E, V, R, OE>>,
    pub(crate) planner: Arc<Planner<D, T, E, V>>,
    pub(crate) topology: Arc<NotificationTopology>,
    pub(crate) completion: Arc<GpuCompletion>,
    pub(crate) control: Arc<ExpansionControl>,
    pub(crate) names: Vec<String>,
    pub(crate) plan_error: PlanErrorFn<E>,
    pub(crate) batch_probe: Option<BatchProbe<D, E>>,
}
