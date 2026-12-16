use crate::a::adapter_error::AdapterError;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::d::library_kernel_source::LibraryKernelSource;
use std::clone::Clone;
use std::result::Result;
use std::string::ToString;

impl KernelRegister {
    pub(crate) fn library_kernel(&self, name: &str) -> Result<Kernel, KernelError> {
        self.library
            .get(name)
            .map(|e| Kernel::Library(e.clone()))
            .map_err(|_| KernelError::UnknownKernel(name.to_string()))
    }
}
