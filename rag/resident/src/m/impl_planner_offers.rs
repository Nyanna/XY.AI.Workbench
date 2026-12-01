use crate::d::engine_state::EngineState;
use crate::k::planner::Planner;
use crate::a::resource_kind::ResourceKind;
use crate::e::state_planner::StatePlanner;
use crate::a::read_planner::readPlanner;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;

impl<D, T, E, V> Planner<D, T, E, V> {
    pub(crate) fn offers(&self, subengine: &str) -> Option<Vec<ResourceKind>> {
        let index = self.engine_index(subengine)?;
        Some(readPlanner(&self.state).engines[index].offers.clone())
    }
}
