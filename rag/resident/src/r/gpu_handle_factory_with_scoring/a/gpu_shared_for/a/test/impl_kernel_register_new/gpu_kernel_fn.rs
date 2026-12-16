use crate::d::kernel_enum::Kernel::Cpu;
use crate::d::kernel_enum::Kernel::Gpu;
use crate::d::kernel_enum::Kernel::Library;
use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel_enum::Kernel;
use crate::c::lib_kernel_entry::LibKernelEntry;
use std::sync::Arc;

pub(crate) fn gpuKernel(k: Kernel) -> Arc<GpuKernel> {
    match k {
        Gpu(g) => g,
        Library(_) | Cpu(_) => panic!("expected gpu kernel"),
    }
}
