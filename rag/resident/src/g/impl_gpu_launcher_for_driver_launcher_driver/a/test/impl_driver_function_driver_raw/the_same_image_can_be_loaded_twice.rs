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
fn the_same_image_can_be_loaded_twice() {
    let loader = loader();
    let image = image(&loader, CodeKind::Ptx);
    let first = loader.load(&image, "probe").unwrap();
    let second = loader.load(&image, "probe").unwrap();
    let (a, b) = (
        first.as_any().downcast_ref::<DriverFunctionDriver>().unwrap(),
        second.as_any().downcast_ref::<DriverFunctionDriver>().unwrap(),
    );
    assert_ne!(a.raw(), b.raw());
}
