use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::d::index::Index;
use crate::l::inner_state::InnerState;
use crate::m::mirrored_index::MirroredIndex;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl GpuManager {
    /// The index wrapped for the Communication-Slot: GPU-built entries become resident with
    /// the stamp of their own write.
    pub(crate) fn mirrored_index(&self) -> Result<Arc<dyn Index>, GpuManagerError> {
        let base = self.inner.index()?;
        Ok(
            Arc::new(MirroredIndex {
                inner: Arc::clone(&self.inner),
                base,
            }),
        )
    }
}
