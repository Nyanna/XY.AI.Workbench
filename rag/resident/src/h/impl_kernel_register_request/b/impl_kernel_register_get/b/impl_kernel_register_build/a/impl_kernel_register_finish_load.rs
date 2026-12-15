use crate::d::build_result::BuildResult;
use crate::a::code_kind::CodeKind;
use crate::c::gpu_kernel::GpuKernel;
use crate::a::kernel_error::KernelError;
use crate::a::kernel_function::KernelFunction;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::a::load_failure::LoadFailure;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use crate::a::kernel_error::KernelError::MissingFunction;
use crate::a::kernel_error::KernelError::ModuleLoadError;
use crate::a::load_failure::LoadFailure::MissingSymbol;
use crate::a::load_failure::LoadFailure::Other;
use crate::a::load_failure::LoadFailure::PtxRejected;

impl KernelRegister {
    pub(crate) fn finish_load(
        &self,
        key: &KernelKey,
        src: &KernelSource,
        result: Result<Arc<dyn KernelFunction>, LoadFailure>,
        kind: CodeKind,
    ) -> BuildResult {
        match result {
            Ok(function) => {
                Ok(
                    Arc::new(GpuKernel {
                        key: key.clone(),
                        function,
                        image_kind: kind,
                    }),
                )
            }
            Err(MissingSymbol(_)) => {
                Err(MissingFunction {
                    kernel: key.name.clone(),
                    symbol: src.entry.to_string(),
                })
            }
            Err(PtxRejected(t)) | Err(Other(t)) => {
                Err(ModuleLoadError(t))
            }
        }
    }
}
