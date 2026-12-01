use crate::b::code_image::CodeImage;
use crate::a::code_kind::CodeKind;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::a::load_failure::LoadFailure;
use crate::c::module_loader::ModuleLoader;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::impl_driver_function_driver_raw::tests::loader::loader;
use std::result::Result::Err;

#[test]
fn invalid_ptx_is_rejected() {
    let image = CodeImage {
        kind: CodeKind::Ptx,
        bytes: b"not ptx".to_vec(),
    };
    assert!(matches!(loader().load(& image, "probe"), Err(LoadFailure::PtxRejected(_))));
}
