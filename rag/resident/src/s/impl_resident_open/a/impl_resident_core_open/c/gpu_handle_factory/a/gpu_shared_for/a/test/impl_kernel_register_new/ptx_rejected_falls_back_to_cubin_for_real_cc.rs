use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::compile_request::CompileRequest;
use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_kernel::FixtureKernel;
use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::a::load_failure::LoadFailure;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_compiler_kernel::MockCompilerKernel;
use crate::a::variant::Variant;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_with_kernel::fixture_withKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_kernel_fn::gpuKernel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::ok_image::ok_image;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::source_kernel::sourceKernel;
use std::boxed::Box;
use std::cmp::PartialEq;
use std::convert::Into;
use std::default::Default;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::code_kind::CodeKind::Ptx;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::load_failure::LoadFailure::PtxRejected;

#[test]
fn ptx_rejected_falls_back_to_cubin_for_real_cc() {
    let f = fixture_withKernel(
        GpuHandle(0),
        Some(ComputeCapability::new(7, 2)),
        Box::new(ok_image),
        Box::new(|img, _| {
            if img.kind == Ptx {
                Err(PtxRejected("too new".into()))
            } else {
                Ok(())
            }
        }),
    );
    f.reg.register_source(sourceKernel("scale")).unwrap();
    let k = gpuKernel(f.reg.request("scale", DTypeD::F32, Variant::default()).unwrap());
    assert_eq!(k.image_kind, CodeKind::Cubin);
    let reqs = f.compiler.requests.lock().unwrap();
    assert_eq!(reqs.len(), 2);
    assert_eq!(reqs[0].arch, "sm_75");
    assert_eq!(reqs[1].arch, "sm_72");
    assert_eq!(reqs[1].kind, CodeKind::Cubin);
}
