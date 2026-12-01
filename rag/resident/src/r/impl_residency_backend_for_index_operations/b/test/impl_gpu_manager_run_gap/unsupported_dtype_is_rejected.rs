use crate::a::d_type::DType;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::config_fixture_test::configFixtureTest;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::invalid_gpu_manager::invalidGpuManager;

#[test]
fn unsupported_dtype_is_rejected() {
    let cfg = GpuManagerConfig {
        dtype: DType::U8,
        ..configFixtureTest()
    };
    assert!(matches!(invalidGpuManager(cfg), GpuManagerError::InvalidConfig(_)));
}
