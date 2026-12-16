use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::b::manager_error::ManagerError::IndexUnavailable;
use std::clone::Clone;

impl IndexManager {
    pub(crate) fn unavailable(&self) -> ManagerError {
        IndexUnavailable {
            index_id: self.index_id.clone(),
        }
    }
}
