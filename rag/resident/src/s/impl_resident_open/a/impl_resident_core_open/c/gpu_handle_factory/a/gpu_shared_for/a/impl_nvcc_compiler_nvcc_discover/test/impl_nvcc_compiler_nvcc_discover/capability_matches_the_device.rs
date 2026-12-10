use crate::a::compute_capability::ComputeCapability;
use crate::b::driver_loader_driver::DriverLoaderDriver;
use crate::c::module_loader::ModuleLoader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::loader::loader;

#[test]
fn capability_matches_the_device() {
    let loader = loader();
    let (major, minor) = loader.context().compute_capability().unwrap();
    let cc = loader.device_capability().unwrap();
    assert_eq!((cc.major, cc.minor), (major as u32, minor as u32));
    assert!(cc.major >= 5);
}
