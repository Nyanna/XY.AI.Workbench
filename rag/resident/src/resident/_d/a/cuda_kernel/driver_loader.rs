//! Loads compiled kernel images into a CUDA context and resolves their entry points.
use std::any::Any;
use std::ffi::CString;
use std::fmt;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use cudarc::driver::result as drv;
use cudarc::driver::{sys, CudaContext};
use crate::resident::_d::_c::_b::_a::_9::_8::_7::_6::_5::_4::_3::_2::_1::target_env::ComputeCapability;
use crate::resident::_d::_c::_b::_a::_9::_8::_7::a::kernel_register::{
    CodeImage, CodeKind, KernelFunction, LoadFailure, ModuleLoader,
};
fn textDriver(e: drv::DriverError) -> String {
    e.to_string()
}
struct ModuleOwnerDriver {
    ctx: Arc<CudaContext>,
    raw: sys::CUmodule,
}
unsafe impl Send for ModuleOwnerDriver {}
unsafe impl Sync for ModuleOwnerDriver {}
impl Drop for ModuleOwnerDriver {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { drv::module::unload(self.raw) };
        }
    }
}
/// A kernel entry point; keeps its module loaded for as long as it lives.
pub struct DriverFunctionDriver {
    symbol: String,
    raw: sys::CUfunction,
    module: Arc<ModuleOwnerDriver>,
}
unsafe impl Send for DriverFunctionDriver {}
unsafe impl Sync for DriverFunctionDriver {}
impl DriverFunctionDriver {
    pub(super) fn raw(&self) -> sys::CUfunction {
        self.raw
    }
    pub(super) fn context(&self) -> &Arc<CudaContext> {
        &self.module.ctx
    }
}
impl fmt::Debug for DriverFunctionDriver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DriverFunction({})", self.symbol)
    }
}
impl KernelFunction for DriverFunctionDriver {
    fn symbol(&self) -> &str {
        &self.symbol
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
pub struct DriverLoaderDriver {
    ctx: Arc<CudaContext>,
    capability: ComputeCapability,
}
impl DriverLoaderDriver {
    /// Retains the primary context of device `ordinal`.
    pub fn new(ordinal: u32) -> Result<DriverLoaderDriver, String> {
        let ctx = catch_unwind(AssertUnwindSafe(|| CudaContext::new(ordinal as usize)))
            .map_err(|_| "CUDA driver could not be loaded".to_string())?
            .map_err(textDriver)?;
        DriverLoaderDriver::from_context(ctx)
    }
    pub fn from_context(ctx: Arc<CudaContext>) -> Result<DriverLoaderDriver, String> {
        let (major, minor) = ctx.compute_capability().map_err(textDriver)?;
        Ok(DriverLoaderDriver {
            ctx,
            capability: ComputeCapability::new(major as u32, minor as u32),
        })
    }
    pub fn context(&self) -> &Arc<CudaContext> {
        &self.ctx
    }
}
impl ModuleLoader for DriverLoaderDriver {
    fn device_capability(&self) -> Option<ComputeCapability> {
        Some(self.capability)
    }
    fn load(
        &self,
        image: &CodeImage,
        symbol: &str,
    ) -> Result<Arc<dyn KernelFunction>, LoadFailure> {
        let name = CString::new(symbol).map_err(|e| LoadFailure::Other(e.to_string()))?;
        self.ctx.bind_to_thread().map_err(|e| LoadFailure::Other(textDriver(e)))?;
        let mut data = image.bytes.clone();
        data.push(0);
        let raw = unsafe { drv::module::load_data(data.as_ptr().cast()) }
            .map_err(|e| {
                if image.kind == CodeKind::Ptx {
                    LoadFailure::PtxRejected(textDriver(e))
                } else {
                    LoadFailure::Other(textDriver(e))
                }
            })?;
        let module = Arc::new(ModuleOwnerDriver {
            ctx: Arc::clone(&self.ctx),
            raw,
        });
        let function = unsafe { drv::module::get_function(raw, name) }
            .map_err(|e| {
                if e.0 == sys::CUresult::CUDA_ERROR_NOT_FOUND {
                    LoadFailure::MissingSymbol(symbol.to_string())
                } else {
                    LoadFailure::Other(textDriver(e))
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
#[cfg(test)]
#[path = "test/driver_loader.rs"]
mod tests;
