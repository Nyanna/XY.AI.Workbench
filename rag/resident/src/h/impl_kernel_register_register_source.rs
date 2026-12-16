use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::a::lock::lock;
use crate::a::kernel_error::KernelError::Unavailable;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl KernelRegister {
    pub(crate) fn register_source(&self, src: KernelSource) -> Result<(), KernelError> {
        let mut sources = lock(&self.sources);
        if sources.contains_key(src.name) {
            return Err(
                Unavailable(
                    format!("kernel source '{}' is already registered", src.name),
                ),
            );
        }
        sources.insert(src.name, src);
        Ok(())
    }
}
