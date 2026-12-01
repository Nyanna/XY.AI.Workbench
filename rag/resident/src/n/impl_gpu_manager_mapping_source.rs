use crate::m::gpu_manager::GpuManager;
use crate::l::inner_state::InnerState;
use crate::m::manager_mapping_source::ManagerMappingSource;
use crate::k::mapping_source::MappingSource;
use std::clone::Clone;
use std::sync::Arc;

impl GpuManager {
    pub(crate) fn mapping_source(&self) -> Arc<dyn MappingSource> {
        Arc::new(ManagerMappingSource {
            inner: Arc::clone(&self.inner),
        })
    }
}
