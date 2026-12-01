use crate::c::kernel_state::KernelState;
use std::sync::Mutex;

/// Register of CPU score kernels. Kernels are defined once and become live on first request.
pub(crate) struct CpuKernelRegister {
    pub(crate) state: Mutex<KernelState>,
}

#[cfg(test)]
#[path = "test/cpu_kernel_register.rs"]
mod tests;
