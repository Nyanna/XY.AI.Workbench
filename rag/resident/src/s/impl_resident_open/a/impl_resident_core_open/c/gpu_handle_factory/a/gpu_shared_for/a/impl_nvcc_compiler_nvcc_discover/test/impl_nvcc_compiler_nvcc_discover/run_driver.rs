#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::buffer::Buffer;
use crate::a::driver_launcher_driver::DriverLauncherDriver;
use crate::f::gpu_launcher::GpuLauncher;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::rig_driver::RigDriver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::config_driver::configDriver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::params_driver::paramsDriver;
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
