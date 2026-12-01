use crate::c::capability_set::CapabilitySet;
use crate::k::planner::Planner;
use crate::e::state_planner::StatePlanner;
use crate::a::read_planner::readPlanner;
use std::clone::Clone;

impl<D, T, E, V> Planner<D, T, E, V> {
    /// Union of the capability sets of all sub-engines.
    pub(crate) fn capabilities(&self) -> CapabilitySet {
        readPlanner(&self.state).capabilities.clone()
    }
}
