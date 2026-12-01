use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::c::kernel_state::KernelState;
use std::default::Default;
use std::sync::Mutex;

impl CpuKernelRegister {
    pub(crate) fn new() -> Self {
        Self {
            state: Mutex::new(KernelState::default()),
        }
    }
}
