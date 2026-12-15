use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel::Kernel;
use crate::c::lib_kernel_entry::LibKernelEntry;
use std::sync::Arc;
use crate::d::kernel::Kernel::Cpu;
use crate::d::kernel::Kernel::Gpu;
use crate::d::kernel::Kernel::Library;

pub(crate) fn gpuKernel(k: Kernel) -> Arc<GpuKernel> {
    match k {
        Gpu(g) => g,
        Library(_) | Cpu(_) => panic!("expected gpu kernel"),
    }
}
