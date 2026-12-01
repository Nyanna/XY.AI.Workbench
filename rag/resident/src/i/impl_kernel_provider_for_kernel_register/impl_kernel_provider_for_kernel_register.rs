use crate::a::d_type::DType;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::e::kernel_provider::KernelProvider;
use crate::g::kernel_register::KernelRegister;
use crate::a::variant::Variant;
use std::result::Result;

impl KernelProvider for KernelRegister {
    fn is_resident(&self, name: &str, dtype: DType) -> bool {
        KernelRegister::is_resident(self, name, dtype)
    }

    fn request(
        &self,
        name: &str,
        dtype: DType,
        variant: Variant,
    ) -> Result<Kernel, KernelError> {
        KernelRegister::request(self, name, dtype, variant)
    }
}
