use crate::e::load_manager::LoadManager;
use crate::c::state_load_strategy::StateLoadStrategy;
use std::sync::MutexGuard;

impl LoadManager {
    pub(crate) fn lock(&self) -> MutexGuard<'_, StateLoadStrategy> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}
