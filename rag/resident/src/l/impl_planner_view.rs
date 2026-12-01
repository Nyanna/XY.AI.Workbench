use crate::c::capability_set::CapabilitySet;
use crate::d::engine_state::EngineState;
use crate::g::engine_view::EngineView;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::state_planner::StatePlanner;
use crate::h::view::View;
use crate::a::push_unique::push_unique;
use crate::a::read_planner::readPlanner;
use std::clone::Clone;
use std::iter::Iterator;
use std::vec::Vec;

impl<D, T, E, V> Planner<D, T, E, V> {
    pub(crate) fn view(&self) -> View {
        let state = readPlanner(&self.state);
        let engines = self
            .engines
            .iter()
            .zip(&state.engines)
            .map(|((name, engine), entry)| {
                let mut queues = Vec::new();
                for (queue, _) in &entry.capabilities {
                    push_unique(&mut queues, *queue);
                }
                EngineView {
                    name: name.clone(),
                    engine: engine.clone(),
                    queues,
                    offers: entry.offers.clone(),
                }
            })
            .collect();
        View {
            started: state.started,
            engines,
            capabilities: state.capabilities.clone(),
            queue_capabilities: state.queue_capabilities.clone(),
        }
    }
}
