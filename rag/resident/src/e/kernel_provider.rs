use crate::a::d_type_d::DTypeD;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::a::variant::Variant;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

/// Source of kernels for one sub-engine. The core obtains every kernel through it.
pub(crate) trait KernelProvider: Send + Sync {
    fn request(
        &self,
        name: &str,
        dtype: DTypeD,
        variant: Variant,
    ) -> Result<Kernel, KernelError>;
    /// Whether a kernel of that name and element type currently sits in memory.
    fn is_resident(&self, name: &str, dtype: DTypeD) -> bool;
}
