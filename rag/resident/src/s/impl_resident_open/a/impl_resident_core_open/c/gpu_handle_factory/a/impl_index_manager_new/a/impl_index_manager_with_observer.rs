use crate::b::cycle_observer::CycleObserver;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::phase_manager::PhaseManager;
use crate::e::state_manager::StateManager;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;
use crate::b::phase_manager::PhaseManager::Inactive;

impl IndexManager {
    pub(crate) fn with_observer(index_id: IndexId, observer: Arc<dyn CycleObserver>) -> Self {
        IndexManager {
            index_id,
            state: Mutex::new(StateManager {
                index: None,
                phase: Inactive,
            }),
            observer,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_index_manager_with_observer.rs"]
mod tests;
