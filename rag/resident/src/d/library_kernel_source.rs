use crate::c::lib_kernel_entry::LibKernelEntry;
use std::clone::Clone;
use std::vec::Vec;

#[derive(Clone, Debug)]
pub(crate) struct LibraryKernelSource {
    pub(crate) entries: Vec<LibKernelEntry>,
}

#[cfg(test)]
#[path = "test/library_kernel_source.rs"]
mod tests;
