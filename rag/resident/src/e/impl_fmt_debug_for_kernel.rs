use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel_enum::Kernel;
use crate::c::lib_kernel_entry::LibKernelEntry;
use std::fmt;

impl fmt::Debug for Kernel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Kernel::Gpu(k) => f.debug_tuple("Gpu").field(k).finish(),
            Kernel::Library(e) => f.debug_tuple("Library").field(e).finish(),
            Kernel::Cpu(_) => f.write_str("Cpu"),
        }
    }
}
