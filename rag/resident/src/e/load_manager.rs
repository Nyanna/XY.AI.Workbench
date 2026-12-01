use crate::a::geometry_load_strategy::GeometryLoadStrategy;
use crate::d::index::Index;
use crate::a::load_policy::LoadPolicy;
use crate::c::state_load_strategy::StateLoadStrategy;
use std::sync::Arc;
use std::sync::Mutex;

/// Thread-safe tiering: summaries first and longest, vector segments warm and evictable.
pub(crate) struct LoadManager {
    pub(crate) index: Arc<dyn Index>,
    pub(crate) geometry: Arc<dyn GeometryLoadStrategy>,
    pub(crate) policy: LoadPolicy,
    pub(crate) state: Mutex<StateLoadStrategy>,
}

#[cfg(test)]
#[path = "test/load_manager.rs"]
mod tests;
