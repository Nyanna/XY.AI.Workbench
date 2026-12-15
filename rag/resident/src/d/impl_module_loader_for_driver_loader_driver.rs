use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::a::compute_capability::ComputeCapability;
use crate::b::driver_function_driver::DriverFunctionDriver;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::a::kernel_function::KernelFunction;
use crate::a::load_failure::LoadFailure;
use crate::c::module_loader::ModuleLoader;
use crate::a::module_owner_driver::ModuleOwnerDriver;
use crate::a::text_driver::textDriver;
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
use crate::a::code_kind::CodeKind::Ptx;
use crate::a::load_failure::LoadFailure::MissingSymbol;
use crate::a::load_failure::LoadFailure::Other;
use crate::a::load_failure::LoadFailure::PtxRejected;
use cudarc::driver::result::module::get_function;
use cudarc::driver::result::module::load_data;

impl ModuleLoader for DriverLoaderDriver {
    fn device_capability(&self) -> Option<ComputeCapability> {
        Some(self.capability)
    }

    fn load(
        &self,
        image: &CodeImage,
        symbol: &str,
    ) -> Result<Arc<dyn KernelFunction>, LoadFailure> {
        let name = CString::new(symbol).map_err(|e| Other(e.to_string()))?;
        self.ctx.bind_to_thread().map_err(|e| Other(textDriver(e)))?;
        let mut data = image.bytes.clone();
        data.push(0);
        let raw = unsafe { load_data(data.as_ptr().cast()) }
            .map_err(|e| {
                if image.kind == Ptx {
                    PtxRejected(textDriver(e))
                } else {
                    Other(textDriver(e))
                }
            })?;
        let module = Arc::new(ModuleOwnerDriver {
            ctx: Arc::clone(&self.ctx),
            raw,
        });
        let function = unsafe { get_function(raw, name) }
            .map_err(|e| {
                if e.0 == sys::CUresult::CUDA_ERROR_NOT_FOUND {
                    MissingSymbol(symbol.to_string())
                } else {
                    Other(textDriver(e))
                }
            })?;
        Ok(
            Arc::new(DriverFunctionDriver {
                symbol: symbol.to_string(),
                raw: function,
                module,
            }),
        )
    }
}
