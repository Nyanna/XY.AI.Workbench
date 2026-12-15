use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use std::clone::Clone;
use crate::b::manager_error::ManagerError::IndexUnavailable;

impl IndexManager {
    pub(crate) fn unavailable(&self) -> ManagerError {
        IndexUnavailable {
            index_id: self.index_id.clone(),
        }
    }
}
