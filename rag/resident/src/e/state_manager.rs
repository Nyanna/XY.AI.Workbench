use crate::d::index::Index;
use crate::b::phase_manager::PhaseManager;
use std::option::Option;
use std::sync::Arc;

pub(crate) struct StateManager {
    pub(crate) index: Option<Arc<dyn Index>>,
    pub(crate) phase: PhaseManager,
}
