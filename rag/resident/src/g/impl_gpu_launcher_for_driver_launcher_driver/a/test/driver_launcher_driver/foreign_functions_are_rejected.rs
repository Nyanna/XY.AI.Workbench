#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::buffer::Buffer;
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::DriverLauncherDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::foreign_function::ForeignFunction;
use crate::f::gpu_launcher::GpuLauncher;
use crate::a::kernel_function::KernelFunction;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::rig_driver::RigDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::assert_rejected::assert_rejected;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::config_driver::configDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::params_driver::paramsDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::rig_driver_fn::rigDriver;
use std::sync::Arc;

#[test]
fn foreign_functions_are_rejected() {
    let rig = rigDriver();
    let foreign: Arc<dyn KernelFunction> = Arc::new(ForeignFunction);
    let result = DriverLauncherDriver
        .launch(&foreign, &rig.lane, &configDriver(), &paramsDriver(rig.buffer.ptr as u64, 1, 0));
    assert_rejected(&rig, result);
}
