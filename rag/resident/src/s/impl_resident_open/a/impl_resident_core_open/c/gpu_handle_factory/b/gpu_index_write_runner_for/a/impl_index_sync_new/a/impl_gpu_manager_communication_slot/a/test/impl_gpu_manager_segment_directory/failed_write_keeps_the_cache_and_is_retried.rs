#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::e::lane::Lane;
use crate::a::vram_table::VramTable;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::lane_fixture::laneFixture;
use crate::a::lock::lock;
use std::string::ToString;
use std::sync::atomic::Ordering;

#[test]
fn failed_write_keeps_the_cache_and_is_retried() {
    let f = FixtureFixture::new();
    f.resident(3);
    let mut lane = laneFixture();
    f.services.fail_kernel_table.store(true, Ordering::SeqCst);
    let err = f.manager.sync_to_vram(&mut lane).unwrap_err();
    assert_eq!(err, GpuManagerError::VramSync("kernel table write failed".to_string()));
    f.services.fail_kernel_table.store(false, Ordering::SeqCst);
    let table = f.manager.sync_to_vram(&mut lane).unwrap();
    assert_eq!(table.segment_count, 1);
    assert_eq!(lock(& f.services.tables).len(), 1);
}
