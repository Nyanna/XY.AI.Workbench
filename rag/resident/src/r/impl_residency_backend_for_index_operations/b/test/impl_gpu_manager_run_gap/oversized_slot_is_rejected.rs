use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::config_fixture_test::configFixtureTest;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::invalid_gpu_manager::invalidGpuManager;

#[test]
fn oversized_slot_is_rejected() {
    let cfg = GpuManagerConfig {
        class: SlotClass::custom(65_535).unwrap(),
        dim: u32::MAX,
        ..configFixtureTest()
    };
    assert!(matches!(invalidGpuManager(cfg), GpuManagerError::InvalidConfig(_)));
}
