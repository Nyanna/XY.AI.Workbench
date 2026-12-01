use crate::d::library_kernel_source::LibraryKernelSource;

impl LibraryKernelSource {
    pub(crate) fn source_name(&self) -> &'static str {
        "candle"
    }
}
