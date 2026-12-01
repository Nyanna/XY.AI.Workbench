use crate::a::adapter_error::AdapterError;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::library_kernel_source_fn::library_kernel_source;
use std::convert::Into;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn kernel_source_listing() {
    let source = library_kernel_source();
    assert_eq!(source.source_name(), "candle");
    let listed: Vec<(&str, usize)> = source
        .kernels()
        .iter()
        .map(|e| (e.name, e.arity))
        .collect();
    assert_eq!(
        listed, vec![("matmul", 2), ("add", 2), ("mul", 2), ("softmax_last_dim", 1)]
    );
    let again = library_kernel_source();
    let again_listed: Vec<(&str, usize)> = again
        .kernels()
        .iter()
        .map(|e| (e.name, e.arity))
        .collect();
    assert_eq!(listed, again_listed);
    assert_eq!(source.get("add").unwrap().name, "add");
    assert_eq!(
        source.get("conv2d").unwrap_err(), AdapterError::UnknownKernel("conv2d".into())
    );
}
