use crate::a::d_type::DType;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::config_fixture_test::configFixtureTest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::invalid_gpu_manager::invalidGpuManager;

#[test]
fn unsupported_dtype_is_rejected() {
    let cfg = GpuManagerConfig {
        dtype: DType::U8,
        ..configFixtureTest()
    };
    assert!(matches!(invalidGpuManager(cfg), GpuManagerError::InvalidConfig(_)));
}
