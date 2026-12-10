use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel::MockCompilerKernel;
use crate::a::variant::Variant;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel_fn::fixtureKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::key_kernel::keyKernel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::Some;

#[test]
fn source_text_and_file_name() {
    let f = fixtureKernel();
    f.reg.register_source(sourceKernel("scale")).unwrap();
    let mut k = keyKernel("scale");
    k.dtype = DType::F16;
    k.variant = Variant {
        dim: Some(384),
        tile: Some(16),
    };
    f.reg.get(&k).unwrap();
    let req = f.compiler.requests.lock().unwrap()[0].clone();
    assert_eq!(req.file_name, "scale_f16_sm_75_d384_t16.cu");
    assert_eq!(req.arch, "sm_75");
    assert_eq!(req.kind, CodeKind::Ptx);
    assert!(req.source.starts_with("#include <cuda_fp16.h>"));
    assert!(req.source.contains("typedef __half T;"));
    assert!(req.source.contains("#define DIM 384"));
    assert!(req.source.contains("#define TILE 16"));
    assert!(req.source.contains("warp_reduce_sum"));
    assert!(req.source.contains("warp_reduce_max"));
    assert!(req.source.ends_with("void k() {}"));
    f.reg.get(&keyKernel("scale")).unwrap();
    let req = f.compiler.requests.lock().unwrap()[1].clone();
    assert_eq!(req.file_name, "scale_f32_sm_75.cu");
    assert!(! req.source.contains("#define DIM"));
    assert!(! req.source.contains("#define TILE"));
    assert!(req.source.contains("typedef float T;"));
}
