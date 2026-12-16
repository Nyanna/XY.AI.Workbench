use crate::a::planner_config_error::PlannerConfigError::UnknownSubengine;
use crate::d::engine_state::EngineState;
use crate::k::planner::Planner;
use crate::a::planner_config_error::PlannerConfigError;
use crate::a::resource_kind::ResourceKind;
use crate::e::state_planner::StatePlanner;
use crate::a::push_unique::push_unique;
use crate::a::write_planner::writePlanner;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl<D, T, E, V> Planner<D, T, E, V> {
    /// Extends a sub-engine's offers. Offers only grow.
    pub(crate) fn add_offer(
        &self,
        subengine: &str,
        kind: ResourceKind,
    ) -> Result<(), PlannerConfigError> {
        let index = self
            .engine_index(subengine)
            .ok_or_else(|| UnknownSubengine(subengine.to_string()))?;
        push_unique(&mut writePlanner(&self.state).engines[index].offers, kind);
        Ok(())
    }
}
