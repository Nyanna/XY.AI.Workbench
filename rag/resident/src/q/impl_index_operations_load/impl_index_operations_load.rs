use crate::d::index::Index;
use crate::f::index_manager::IndexManager;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::b::manager_error::ManagerError;
use std::convert::From;
use std::ops::FnMut;
use std::result::Result;
use std::sync::Arc;

impl IndexOperations {
    pub(crate) fn load<R>(
        &self,
        mut op: impl FnMut(&Arc<dyn Index>, &LoadedQueue) -> Result<R, IndexOpError>,
    ) -> Result<R, IndexOpError> {
        let cycle = self
            .manager
            .run_cycle("load", |index| self.load_with_retry(index, &mut op))
            .map_err(IndexOpError::from)?;
        cycle
    }
}
