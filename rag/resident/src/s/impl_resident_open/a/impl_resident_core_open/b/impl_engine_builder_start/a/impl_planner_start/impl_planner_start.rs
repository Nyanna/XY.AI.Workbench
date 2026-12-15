use crate::c::capability_set::CapabilitySet;
use crate::d::engine_state::EngineState;
use crate::a::name::Name;
use crate::k::planner::Planner;
use crate::a::planner_config_error::PlannerConfigError;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::state_planner::StatePlanner;
use crate::f::subengine::Subengine;
use crate::a::lock::lock;
use crate::a::push_unique::push_unique;
use crate::a::write_planner::writePlanner;
use log::debug;
use std::clone::Clone;
use std::collections::HashMap;
use std::iter::Extend;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::planner_config_error::PlannerConfigError::StartFailed;

impl<D, T, E, V> Planner<D, T, E, V> {
    /// Starts every sub-engine in configuration order, then collects capabilities and offers.
    /// Idempotent after success; on the first failure the planner stays not started.
    pub(crate) fn start(&self) -> Result<(), PlannerConfigError> {
        let _serial = lock(&self.start_lock);
        if self.is_started() {
            return Ok(());
        }
        for (name, engine) in &self.engines {
            engine
                .start()
                .map_err(|reason| StartFailed {
                    subengine: name.clone(),
                    reason,
                })?;
        }
        let collected: Vec<(Vec<(QueueKind, CapabilitySet)>, Vec<ResourceKind>)> = self
            .engines
            .iter()
            .map(|(_, engine)| (engine.capabilities(), engine.offers()))
            .collect();
        let mut state = writePlanner(&self.state);
        let mut capabilities = CapabilitySet::new();
        let mut queue_capabilities: HashMap<QueueKind, CapabilitySet> = HashMap::new();
        for (entry, (caps, offers)) in state.engines.iter_mut().zip(collected) {
            for (queue, set) in &caps {
                union_into(&mut capabilities, set);
                union_into(queue_capabilities.entry(*queue).or_default(), set);
            }
            entry.capabilities = caps;
            for kind in offers {
                push_unique(&mut entry.offers, kind);
            }
        }
        state.capabilities = capabilities;
        state.queue_capabilities = queue_capabilities;
        state.started = true;
        debug!("planner started with {} sub-engines", self.engines.len());
        Ok(())
    }
}

pub(crate) fn union_into(target: &mut CapabilitySet, source: &CapabilitySet) {
    target.extend(source.iter().map(|(a, v)| (a.clone(), v.clone())));
}
