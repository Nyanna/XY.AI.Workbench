#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::buffer::Buffer;
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::DriverLauncherDriver;
use crate::f::gpu_launcher::GpuLauncher;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::rig_driver::RigDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::assert_rejected::assert_rejected;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::params_driver::paramsDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::rig_driver_fn::rigDriver;

#[test]
fn invalid_configuration_is_rejected() {
    let rig = rigDriver();
    let cfg = LaunchConfig {
        grid: 0,
        block: 128,
        dynamic_shared: 0,
    };
    let result = DriverLauncherDriver
        .launch(&rig.function, &rig.lane, &cfg, &paramsDriver(rig.buffer.ptr as u64, 1, 0));
    assert_rejected(&rig, result);
}
