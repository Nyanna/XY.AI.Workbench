use crate::b::cycle_observer::CycleObserver;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use std::ops::FnOnce;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl IndexManager {
    pub(crate) fn run_cycle<R, F>(&self, name: &str, f: F) -> Result<R, ManagerError>
    where
        F: FnOnce(&Arc<dyn Index>) -> R,
    {
        let index = self.index()?;
        let _scope = self.observer.enter(&self.index_id, name);
        Ok(f(&index))
    }
}

#[cfg(test)]
#[path = "test/impl_index_manager_run_cycle.rs"]
mod tests;
