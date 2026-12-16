use crate::d::library_kernel_source::LibraryKernelSource;
use crate::e::library_kernel_source_fn::a::build_source::build_source::build_source;
use std::clone::Clone;
use std::sync::OnceLock;

pub(crate) fn library_kernel_source() -> LibraryKernelSource {
    static SOURCE: OnceLock<LibraryKernelSource> = OnceLock::new();
    SOURCE.get_or_init(build_source).clone()
}

#[cfg(test)]
#[path = "test/library_kernel_source_fn.rs"]
mod tests;
