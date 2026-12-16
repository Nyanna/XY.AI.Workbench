use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::all_kernel::ALLKernel;
use crate::a::arch_level::ArchLevel;
use crate::a::d_type_d::DTypeD;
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
