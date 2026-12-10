use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::a::compute_capability::ComputeCapability;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_function_gpu::DriverFunctionGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_loader_gpu::DriverLoaderGpu;
use crate::a::kernel_function::KernelFunction;
use crate::a::load_failure::LoadFailure;
use crate::c::module_loader::ModuleLoader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::module_owner_gpu::ModuleOwnerGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::text_gpu_kernel::textGpuKernel;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys::cudaError_enum as CUresult;
use cudarc::driver::sys;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::ffi::CString;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;

impl ModuleLoader for DriverLoaderGpu {
    fn device_capability(&self) -> Option<ComputeCapability> {
            Some(self.cc)
        }

    fn load(
            &self,
            image: &CodeImage,
            symbol: &str,
        ) -> Result<Arc<dyn KernelFunction>, LoadFailure> {
            self.ctx.bind_to_thread().map_err(|e| LoadFailure::Other(textGpuKernel(e)))?;
            let mut data = image.bytes.clone();
            data.push(0);
            let raw = unsafe { drv::module::load_data(data.as_ptr().cast()) }
                .map_err(|e| {
                    if image.kind == CodeKind::Ptx {
                        LoadFailure::PtxRejected(textGpuKernel(e))
                    } else {
                        LoadFailure::Other(textGpuKernel(e))
                    }
                })?;
            let module = Arc::new(ModuleOwnerGpu {
                ctx: Arc::clone(&self.ctx),
                raw,
            });
            let name = CString::new(symbol)
                .map_err(|e| LoadFailure::Other(e.to_string()))?;
            let func = unsafe { drv::module::get_function(raw, name) }
                .map_err(|e| {
                    if e.0 == sys::CUresult::CUDA_ERROR_NOT_FOUND {
                        LoadFailure::MissingSymbol(symbol.to_string())
                    } else {
                        LoadFailure::Other(textGpuKernel(e))
                    }
                })?;
            Ok(
                Arc::new(DriverFunctionGpu {
                    symbol: symbol.to_string(),
                    raw: func,
                    _module: module,
                }),
            )
        }
}
