#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::module_owner_gpu::ModuleOwnerGpu;
use std::marker::Send;

unsafe impl Send for ModuleOwnerGpu {}
