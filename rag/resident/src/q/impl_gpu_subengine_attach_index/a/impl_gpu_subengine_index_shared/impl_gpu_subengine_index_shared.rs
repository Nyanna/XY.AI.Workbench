use crate::g::allocator_set::AllocatorSet;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::index_shared::IndexShared;
use crate::h::reserved_vram::ReservedVram;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use std::clone::Clone;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl GpuSubengine {
    pub(crate) fn index_shared(&self) -> Result<Arc<IndexShared>, GpuError> {
        let reserved = self.vram.reserved()?;
        let sink = self.backend.table_sink(self.info.ordinal);
        let root = self.backend.root_slot(self.info.ordinal);
        let mut slot = lock(&self.segments);
        if let Some(shared) = slot.as_ref() {
            return Ok(Arc::clone(shared));
        }
        let built = Arc::new(
            IndexShared::new(Arc::clone(reserved.allocators()), sink, root)?,
        );
        *slot = Some(Arc::clone(&built));
        Ok(built)
    }
}
