use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::d::library_kernel_source::LibraryKernelSource;

impl LibraryKernelSource {
    pub(crate) fn kernels(&self) -> &[LibKernelEntry] {
        &self.entries
    }
}
