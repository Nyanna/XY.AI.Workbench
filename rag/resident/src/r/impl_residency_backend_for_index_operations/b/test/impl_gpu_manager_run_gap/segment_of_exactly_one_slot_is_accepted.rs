use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::missing_index::MissingIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::slot_bytes_fixture::SLOT_BYTESFixture;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::build_with::build_with;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::config_fixture_test::configFixtureTest;
use std::sync::Arc;

#[test]
fn segment_of_exactly_one_slot_is_accepted() {
    let cfg = GpuManagerConfig {
        segment_bytes: SLOT_BYTESFixture,
        ..configFixtureTest()
    };
    assert!(build_with(cfg, Arc::new(MissingIndex)).is_ok());
}
