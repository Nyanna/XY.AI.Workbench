use crate::p::gpu_subengine::GpuSubengine;
use crate::j::vram_manager::VramManager;
use std::sync::Arc;

impl GpuSubengine {
    pub(crate) fn vram(&self) -> &Arc<VramManager> {
        &self.vram
    }
}
