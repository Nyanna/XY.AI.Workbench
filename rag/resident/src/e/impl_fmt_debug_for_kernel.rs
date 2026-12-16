use crate::d::kernel_enum::Kernel::Cpu;
use crate::d::kernel_enum::Kernel::Gpu;
use crate::d::kernel_enum::Kernel::Library;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel_enum::Kernel;
use crate::c::lib_kernel_entry::LibKernelEntry;
use std::fmt;

impl Debug for Kernel {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Gpu(k) => f.debug_tuple("Gpu").field(k).finish(),
            Library(e) => f.debug_tuple("Library").field(e).finish(),
            Cpu(_) => f.write_str("Cpu"),
        }
    }
}
