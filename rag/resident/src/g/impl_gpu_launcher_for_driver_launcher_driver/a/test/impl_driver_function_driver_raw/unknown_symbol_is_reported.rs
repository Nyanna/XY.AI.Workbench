use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::a::load_failure::LoadFailure;
use crate::c::module_loader::ModuleLoader;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::impl_driver_function_driver_raw::tests::image::image;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::impl_driver_function_driver_raw::tests::loader::loader;
use std::cmp::PartialEq;
use std::result::Result::Err;

#[test]
fn unknown_symbol_is_reported() {
    let loader = loader();
    let result = loader.load(&image(&loader, CodeKind::Ptx), "nope");
    assert!(matches!(result, Err(LoadFailure::MissingSymbol(name)) if name == "nope"));
}
