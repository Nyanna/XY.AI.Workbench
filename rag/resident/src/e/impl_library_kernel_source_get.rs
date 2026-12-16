use crate::a::adapter_error::AdapterError::UnknownKernel;
use crate::a::adapter_error::AdapterError;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::d::library_kernel_source::LibraryKernelSource;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result;
use std::string::ToString;

impl LibraryKernelSource {
    pub(crate) fn get(&self, name: &str) -> Result<&LibKernelEntry, AdapterError> {
        self.entries
            .iter()
            .find(|e| e.name == name)
            .ok_or_else(|| UnknownKernel(name.to_string()))
    }
}
