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

#[test]
fn empty_manager_writes_nothing() {
    let f = FixtureFixture::new();
    let mut lane = laneFixture();
    let table = f.manager.sync_to_vram(&mut lane).unwrap();
    assert_eq!(table, VramTable { segments_addr : 0, segment_count : 0, version : 0 });
    assert!(lock(& f.services.tables).is_empty());
}
