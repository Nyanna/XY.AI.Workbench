use crate::a::adapter_error::AdapterError;
use crate::b::lib_kernel_fn::LibKernelFn;
use crate::a::lib_tensor::LibTensor;
use std::clone::Clone;

#[derive(Clone)]
pub(crate) struct LibKernelEntry {
    pub(crate) name: &'static str,
    pub(crate) arity: usize,
    pub(crate) run: LibKernelFn,
}
