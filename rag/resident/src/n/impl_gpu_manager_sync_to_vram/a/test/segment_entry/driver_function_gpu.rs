#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::module_owner_gpu::ModuleOwnerGpu;
use cudarc::driver::sys;
use std::string::String;
use std::sync::Arc;

pub(crate) struct DriverFunctionGpu {
        pub(crate) symbol: String,
        pub(crate) raw: sys::CUfunction,
        pub(crate) _module: Arc<ModuleOwnerGpu>,
    }
