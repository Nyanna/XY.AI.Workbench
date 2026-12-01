use crate::d::index::Index;
use crate::f::index_manager::IndexManager;
use crate::e::lazy_index::LazyIndex;
use crate::g::managed_index::ManagedIndex;
use crate::b::manager_error::ManagerError;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl LazyIndex for ManagedIndex {
    fn get(&self) -> Result<Arc<dyn Index>, String> {
        self.manager.index().map_err(|e| e.to_string())
    }
}
