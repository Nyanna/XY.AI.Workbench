use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::c::lib_kernel_entry::LibKernelEntry;
use std::fmt;

impl Debug for LibKernelEntry {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("LibKernelEntry")
            .field("name", &self.name)
            .field("arity", &self.arity)
            .finish()
    }
}
