use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::i::manager_segment_directory::ManagerSegmentDirectory;
use crate::h::mapping_store::MappingStore;
use crate::g::segment_directory::SegmentDirectory;
use std::clone::Clone;
use std::sync::Arc;

impl GpuManager {
    pub(crate) fn segment_directory(&self) -> Arc<dyn SegmentDirectory> {
        Arc::new(ManagerSegmentDirectory {
            store: Arc::clone(self.inner.services.mapping_store()),
        })
    }
}

#[cfg(test)]
#[path = "test/impl_gpu_manager_segment_directory.rs"]
mod tests;
