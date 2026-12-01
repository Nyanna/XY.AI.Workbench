use crate::a::compute_capability::ComputeCapability;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::c::module_loader::ModuleLoader;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::impl_driver_function_driver_raw::tests::loader::loader;

#[test]
fn capability_matches_the_device() {
    let loader = loader();
    let (major, minor) = loader.context().compute_capability().unwrap();
    let cc = loader.device_capability().unwrap();
    assert_eq!((cc.major, cc.minor), (major as u32, minor as u32));
    assert!(cc.major >= 5);
}
