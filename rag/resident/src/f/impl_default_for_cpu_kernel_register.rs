use crate::d::cpu_kernel_register::CpuKernelRegister;
use std::default::Default;

impl Default for CpuKernelRegister {
    fn default() -> Self {
        Self::new()
    }
}
