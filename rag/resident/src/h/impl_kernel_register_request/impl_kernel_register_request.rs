use crate::a::kernel_error::KernelError::Unavailable;
use crate::a::arch_level::ArchLevel;
use crate::a::d_type_d::DTypeD;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::a::variant::Variant;
use crate::a::lock::lock;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl KernelRegister {
    pub(crate) fn request(
        &self,
        name: &str,
        dtype: DTypeD,
        variant: Variant,
    ) -> Result<Kernel, KernelError> {
        let arch = self
            .target_arch()
            .ok_or_else(|| Unavailable(
                "no compute capability available".to_string(),
            ));
        match arch {
            Ok(arch) => {
                self.get(
                    &KernelKey {
                        name: name.to_string(),
                        dtype,
                        arch,
                        variant,
                    },
                )
            }
            Err(e) => {
                if lock(&self.sources).contains_key(name) {
                    return Err(e);
                }
                self.library_kernel(name)
            }
        }
    }
}
