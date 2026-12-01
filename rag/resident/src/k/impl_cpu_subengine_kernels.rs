use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::j::cpu_subengine::CpuSubengine;

impl CpuSubengine {
    pub(crate) fn kernels(&self) -> &CpuKernelRegister {
        &self.kernels
    }
}
