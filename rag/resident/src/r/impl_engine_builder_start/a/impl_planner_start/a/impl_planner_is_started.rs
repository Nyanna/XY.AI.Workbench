use crate::k::planner::Planner;
use crate::e::state_planner::StatePlanner;
use crate::a::read_planner::readPlanner;

impl<D, T, E, V> Planner<D, T, E, V> {
    pub(crate) fn is_started(&self) -> bool {
        readPlanner(&self.state).started
    }
}
