use crate::a::kernel_error::KernelError::Unavailable;
use crate::d::gpu_kernel_error::GpuKernelError::Kernel as GpuKernelErrorKernel;
use crate::d::kernel_enum::Kernel::Cpu;
use crate::d::kernel_enum::Kernel::Gpu;
use crate::d::kernel_enum::Kernel::Library;
use crate::a::d_type_d::DTypeD;
use crate::c::gpu_kernel::GpuKernel;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_function::KernelFunction;
use crate::g::kernel_register::KernelRegister;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::a::variant::Variant;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl<const DIM: usize> GpuKernels<DIM> {
    pub(crate) fn function(
        &self,
        name: &'static str,
        dtype: DTypeD,
    ) -> Result<Arc<dyn KernelFunction>, GpuKernelError> {
        let variant = Variant {
            dim: Some(Self::DIM_U32),
            tile: None,
        };
        match self.register.request(name, dtype, variant) {
            Ok(Gpu(k)) => Ok(Arc::clone(&k.function)),
            Ok(Library(_) | Cpu(_)) => {
                Err(
                    GpuKernelErrorKernel(
                        Unavailable(
                            format!(
                                "{name}: resolved to a library kernel, not a gpu kernel"
                            ),
                        ),
                    ),
                )
            }
            Err(e) => Err(GpuKernelErrorKernel(e)),
        }
    }
}
