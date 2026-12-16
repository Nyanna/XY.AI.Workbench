use crate::b::subengine_error::SubengineError::Kernel as SubengineErrorKernel;
use crate::b::compute_path::ComputePath;
use crate::a::d_type_d::DTypeD;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::e::kernel_provider::KernelProvider;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::a::variant::Variant;
use std::result::Result;

impl SubengineCore {
    /// The only way a kernel is obtained.
    pub(crate) fn kernel(&self, path: &ComputePath) -> Result<Kernel, SubengineError> {
        self.kernels
            .request(&path.kernel, path.dtype, path.variant)
            .map_err(SubengineErrorKernel)
    }
}
