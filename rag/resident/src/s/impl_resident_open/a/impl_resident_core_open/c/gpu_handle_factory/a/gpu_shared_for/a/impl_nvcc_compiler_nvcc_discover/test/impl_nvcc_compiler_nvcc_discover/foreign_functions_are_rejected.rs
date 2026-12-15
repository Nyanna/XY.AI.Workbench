use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::buffer::Buffer;
use crate::a::driver_launcher_driver::DriverLauncherDriver;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::foreign_function::ForeignFunction;
use crate::f::gpu_launcher::GpuLauncher;
use crate::a::kernel_function::KernelFunction;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::rig_driver::RigDriver;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::assert_rejected::assert_rejected;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::config_driver::configDriver;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::params_driver::paramsDriver;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::rig_driver_fn::rigDriver;
use std::sync::Arc;

#[test]
fn foreign_functions_are_rejected() {
    let rig = rigDriver();
    let foreign: Arc<dyn KernelFunction> = Arc::new(ForeignFunction);
    let result = DriverLauncherDriver
        .launch(&foreign, &rig.lane, &configDriver(), &paramsDriver(rig.buffer.ptr as u64, 1, 0));
    assert_rejected(&rig, result);
}
