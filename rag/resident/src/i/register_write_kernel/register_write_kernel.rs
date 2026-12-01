use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::i::register_write_kernel::a::write_kernel_source::write_kernel_source;
use std::result::Result;

pub(crate) fn register_write_kernel(reg: &KernelRegister) -> Result<(), KernelError> {
    reg.register_source(write_kernel_source())
}
