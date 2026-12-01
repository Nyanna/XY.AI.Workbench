use crate::c::capability_set::CapabilitySet;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::e::state_planner::StatePlanner;
use crate::a::read_planner::readPlanner;

impl<D, T, E, V> Planner<D, T, E, V> {
    /// Union of the capability sets assigned to one queue.
    pub(crate) fn queue_capabilities(&self, q: QueueKind) -> CapabilitySet {
        readPlanner(&self.state).queue_capabilities.get(&q).cloned().unwrap_or_default()
    }
}
