use crate::d::index::Index;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::e::state_manager::StateManager;
use std::clone::Clone;
use std::result::Result;
use std::sync::Arc;

impl IndexManager {
    pub(crate) fn index(&self) -> Result<Arc<dyn Index>, ManagerError> {
        self.lock().index.clone().ok_or_else(|| self.unavailable())
    }
}
