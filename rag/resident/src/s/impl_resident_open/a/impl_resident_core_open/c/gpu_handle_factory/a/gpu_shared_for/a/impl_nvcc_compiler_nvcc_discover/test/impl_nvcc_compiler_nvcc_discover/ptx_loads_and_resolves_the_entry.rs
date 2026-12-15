use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::driver_function_driver::DriverFunctionDriver;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::a::kernel_function::KernelFunction;
use crate::a::load_failure::LoadFailure;
use crate::c::module_loader::ModuleLoader;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::image::image;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::loader::loader;
use crate::a::code_kind::CodeKind::Ptx;

#[test]
fn ptx_loads_and_resolves_the_entry() {
    let loader = loader();
    let function = loader.load(&image(&loader, Ptx), "probe").unwrap();
    assert_eq!(function.symbol(), "probe");
    assert!(function.as_any().downcast_ref::<DriverFunctionDriver> ().is_some());
}
