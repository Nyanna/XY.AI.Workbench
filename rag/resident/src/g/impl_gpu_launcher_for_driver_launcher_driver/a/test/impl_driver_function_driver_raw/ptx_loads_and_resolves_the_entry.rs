use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::driver_function_driver::DriverFunctionDriver;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::a::kernel_function::KernelFunction;
use crate::a::load_failure::LoadFailure;
use crate::c::module_loader::ModuleLoader;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::impl_driver_function_driver_raw::tests::image::image;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::impl_driver_function_driver_raw::tests::loader::loader;

#[test]
fn ptx_loads_and_resolves_the_entry() {
    let loader = loader();
    let function = loader.load(&image(&loader, CodeKind::Ptx), "probe").unwrap();
    assert_eq!(function.symbol(), "probe");
    assert!(function.as_any().downcast_ref::<DriverFunctionDriver> ().is_some());
}
