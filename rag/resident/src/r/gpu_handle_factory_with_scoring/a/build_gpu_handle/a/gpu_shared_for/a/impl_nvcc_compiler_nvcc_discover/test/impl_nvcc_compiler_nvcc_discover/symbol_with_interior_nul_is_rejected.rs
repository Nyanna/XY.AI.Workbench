use crate::b::code_image::CodeImage;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::a::load_failure::LoadFailure;
use crate::c::module_loader::ModuleLoader;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::image::image;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::loader::loader;
use crate::a::code_kind::CodeKind::Ptx;
use std::result::Result::Err;

#[test]
fn symbol_with_interior_nul_is_rejected() {
    let loader = loader();
    let result = loader.load(&image(&loader, Ptx), "pro\0be");
    assert!(matches!(result, Err(LoadFailure::Other(_))));
}
