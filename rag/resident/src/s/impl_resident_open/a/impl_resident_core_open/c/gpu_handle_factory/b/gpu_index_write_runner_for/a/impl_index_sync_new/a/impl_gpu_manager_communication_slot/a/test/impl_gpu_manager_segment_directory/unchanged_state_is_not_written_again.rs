use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::e::lane::Lane;
use crate::a::stamp::Stamp;
use crate::a::vram_table::VramTable;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::lane_fixture::laneFixture;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;

#[test]
fn unchanged_state_is_not_written_again() {
    let f = FixtureFixture::new();
    f.resident(3);
    let mut lane = laneFixture();
    let first = f.manager.sync_to_vram(&mut lane).unwrap();
    let second = f.manager.sync_to_vram(&mut lane).unwrap();
    assert_eq!(first, second);
    assert_eq!(lock(& f.services.tables).len(), 1);
    f.put(50, 2, 1.0);
    f.manager.ensure(&set(&[50])).unwrap();
    f.apply();
    let third = f.manager.sync_to_vram(&mut lane).unwrap();
    assert_eq!(third, first);
    assert_eq!(lock(& f.services.tables).len(), 1);
}
