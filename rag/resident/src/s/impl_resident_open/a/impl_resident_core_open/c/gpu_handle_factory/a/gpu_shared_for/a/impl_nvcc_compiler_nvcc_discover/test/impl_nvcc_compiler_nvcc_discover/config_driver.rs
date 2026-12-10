#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::count::COUNT;
use crate::a::launch_config::LaunchConfig;

pub(crate) fn configDriver() -> LaunchConfig {
    LaunchConfig {
        grid: COUNT.div_ceil(128),
        block: 128,
        dynamic_shared: 0,
    }
}
