use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::a::write_kernel_source::write_kernel_source;
use std::result::Result;

pub(crate) fn register_write_kernel(reg: &KernelRegister) -> Result<(), KernelError> {
    reg.register_source(write_kernel_source())
}

#[cfg(test)]
#[path = "test/register_write_kernel.rs"]
mod tests;
