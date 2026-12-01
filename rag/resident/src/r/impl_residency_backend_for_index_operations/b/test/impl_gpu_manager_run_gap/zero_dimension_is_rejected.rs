use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::config_fixture_test::configFixtureTest;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::invalid_gpu_manager::invalidGpuManager;

#[test]
fn zero_dimension_is_rejected() {
    let cfg = GpuManagerConfig {
        dim: 0,
        ..configFixtureTest()
    };
    assert!(matches!(invalidGpuManager(cfg), GpuManagerError::InvalidConfig(_)));
}
