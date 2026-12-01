use crate::b::cycle_observer::CycleObserver;
use crate::a::index_id::IndexId;
use crate::e::state_manager::StateManager;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct IndexManager {
    pub(crate) index_id: IndexId,
    pub(crate) state: Mutex<StateManager>,
    pub(crate) observer: Arc<dyn CycleObserver>,
}

#[cfg(test)]
#[path = "test/index_manager.rs"]
mod tests;
