use crate::a::closed_gate::ClosedGate;
use crate::h::expansion_control::ExpansionControl;
use crate::c::notification_topology::NotificationTopology;
use crate::d::plan_error_fn::PlanErrorFn;
use crate::m::proc::Proc;
use std::sync::Arc;
use std::sync::Weak;

pub(crate) struct Expansion<D, T, E, V, R, OE> {
    pub(crate) processor: Weak<Proc<D, T, E, V, R, OE>>,
    pub(crate) topology: Arc<NotificationTopology>,
    pub(crate) control: Arc<ExpansionControl>,
    pub(crate) gate: Arc<ClosedGate>,
    pub(crate) plan_error: PlanErrorFn<E>,
}
