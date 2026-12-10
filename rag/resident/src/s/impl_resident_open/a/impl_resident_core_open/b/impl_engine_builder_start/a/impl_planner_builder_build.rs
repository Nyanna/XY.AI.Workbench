use crate::d::engine_state::EngineState;
use crate::b::idle_notification::IdleNotification;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::k::planner::Planner;
use crate::k::planner_builder::PlannerBuilder;
use crate::e::state_planner::StatePlanner;
use crate::a::task_kind_tag::TaskKindTag;
use std::default::Default;
use std::iter::Iterator;
use std::sync::Mutex;
use std::sync::RwLock;

impl<D, T, E, V> PlannerBuilder<D, T, E, V> {
    /// Starts nothing.
    pub(crate) fn build(self) -> Planner<D, T, E, V> {
        let state = StatePlanner {
            engines: self.engines.iter().map(|_| EngineState::default()).collect(),
            ..StatePlanner::default()
        };
        Planner {
            resolver: self.resolver,
            values: self.values,
            engines: self.engines,
            models: self.models,
            expanders: self.expanders,
            indexes: self.indexes,
            default_model: self.default_model,
            start_lock: Mutex::new(()),
            state: RwLock::new(state),
            idle: Mutex::new(IdleNotification::default()),
        }
    }
}
