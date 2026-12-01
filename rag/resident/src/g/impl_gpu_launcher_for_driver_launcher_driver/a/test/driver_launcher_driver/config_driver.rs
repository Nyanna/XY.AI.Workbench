#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::count::COUNT;
use crate::a::launch_config::LaunchConfig;

pub(crate) fn configDriver() -> LaunchConfig {
    LaunchConfig {
        grid: COUNT.div_ceil(128),
        block: 128,
        dynamic_shared: 0,
    }
}
