use crate::a::d_type_d::DTypeD;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::e::kernel_provider::KernelProvider;
use crate::g::kernel_register::KernelRegister;
use crate::a::variant::Variant;
use std::result::Result;

impl KernelProvider for KernelRegister {
    fn is_resident(&self, name: &str, dtype: DTypeD) -> bool {
        KernelRegister::is_resident(self, name, dtype)
    }

    fn request(
        &self,
        name: &str,
        dtype: DTypeD,
        variant: Variant,
    ) -> Result<Kernel, KernelError> {
        KernelRegister::request(self, name, dtype, variant)
    }
}
