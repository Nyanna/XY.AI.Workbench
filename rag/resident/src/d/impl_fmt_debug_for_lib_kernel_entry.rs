use crate::c::lib_kernel_entry::LibKernelEntry;
use std::fmt;

impl fmt::Debug for LibKernelEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LibKernelEntry")
            .field("name", &self.name)
            .field("arity", &self.arity)
            .finish()
    }
}
