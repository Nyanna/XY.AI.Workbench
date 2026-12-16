use crate::a::adapter_error::AdapterError;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::a::lib_tensor::LibTensor;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::e::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use std::ops::Fn;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn runLibrary(name: &str, args: &[LibTensor]) -> Result<Vec<LibTensor>, AdapterError> {
    let source = library_kernel_source();
    let entry = source.get(name).unwrap();
    (entry.run)(args)
}
