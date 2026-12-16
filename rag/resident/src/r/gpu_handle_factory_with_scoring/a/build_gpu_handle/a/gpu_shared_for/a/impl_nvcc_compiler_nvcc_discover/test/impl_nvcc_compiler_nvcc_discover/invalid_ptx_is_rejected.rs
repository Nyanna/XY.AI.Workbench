use crate::b::code_image::CodeImage;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::a::load_failure::LoadFailure;
use crate::c::module_loader::ModuleLoader;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::loader::loader;
use crate::a::code_kind::CodeKind::Ptx;
use std::result::Result::Err;

#[test]
fn invalid_ptx_is_rejected() {
    let image = CodeImage {
        kind: Ptx,
        bytes: b"not ptx".to_vec(),
    };
    assert!(matches!(loader().load(& image, "probe"), Err(LoadFailure::PtxRejected(_))));
}
