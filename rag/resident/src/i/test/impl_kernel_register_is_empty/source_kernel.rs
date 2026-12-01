#[cfg(test)]
use crate::i::impl_kernel_register_is_empty::tests::all_kernel::ALLKernel;
use crate::a::arch_level::ArchLevel;
use crate::a::d_type::DType;
use crate::b::kernel_source::KernelSource;
use std::option::Option::None;

pub(crate) fn sourceKernel(name: &'static str) -> KernelSource {
    KernelSource {
        name,
        body: "extern \"C\" __global__ void k() {}",
        entry: "k",
        dtypes: ALLKernel,
        precompiled: None,
    }
}
