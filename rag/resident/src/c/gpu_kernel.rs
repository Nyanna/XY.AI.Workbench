use crate::a::code_kind::CodeKind;
use crate::a::kernel_function::KernelFunction;
use crate::b::kernel_key::KernelKey;
use std::clone::Clone;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(crate) struct GpuKernel {
    pub(crate) key: KernelKey,
    pub(crate) function: Arc<dyn KernelFunction>,
    pub(crate) image_kind: CodeKind,
}
