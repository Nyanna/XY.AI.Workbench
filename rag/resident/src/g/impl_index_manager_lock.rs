use crate::f::index_manager::IndexManager;
use crate::e::state_manager::StateManager;
use std::sync::MutexGuard;

impl IndexManager {
    pub(crate) fn lock(&self) -> MutexGuard<'_, StateManager> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}
