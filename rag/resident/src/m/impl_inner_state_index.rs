use crate::e::gpu_manager_error::GpuManagerError::Index as GpuManagerErrorIndex;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::d::index::Index;
use crate::l::inner_state::InnerState;
use crate::e::lazy_index::LazyIndex;
use std::result::Result;
use std::sync::Arc;

impl InnerState {
    pub(crate) fn index(&self) -> Result<Arc<dyn Index>, GpuManagerError> {
        self.index.get().map_err(GpuManagerErrorIndex)
    }
}
