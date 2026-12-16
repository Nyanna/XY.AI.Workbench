use crate::h::gpu_kernels::GpuKernels;
use crate::f::gpu_launcher::GpuLauncher;
use crate::g::kernel_register::KernelRegister;
use std::sync::Arc;
use std::sync::Mutex;

impl<const DIM: usize> GpuKernels<DIM> {
    pub(crate) fn new(register: Arc<KernelRegister>, launcher: Arc<dyn GpuLauncher>) -> Self {
        let _dimension = Self::DIM_U32;
        GpuKernels {
            register,
            launcher,
            launched: Mutex::new(0),
        }
    }
}
