#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::buffer::Buffer;
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::DriverLauncherDriver;
use crate::f::gpu_launcher::GpuLauncher;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::rig_driver::RigDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::config_driver::configDriver;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::params_driver::paramsDriver;
use std::result::Result;
use std::string::String;

pub(crate) fn runDriver(rig: &RigDriver, value: u32, spin: u64) -> Result<(), String> {
    DriverLauncherDriver
        .launch(
            &rig.function,
            &rig.lane,
            &configDriver(),
            &paramsDriver(rig.buffer.ptr as u64, value, spin),
        )
}
