use crate::a::addr::Addr;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
use crate::e::lane::Lane;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::max_tokens_fixture::MAX_TOKENSFixture;
use crate::g::record::Record;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::slots_per_segment::SLOTS_PER_SEGMENT;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::slot_bytes_fixture::SLOT_BYTESFixture;
use crate::j::state_state::StateState;
use crate::a::vram_table::VramTable;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::lane_fixture::laneFixture;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::u32_at::u32_at;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::u64_at::u64_at;
use std::ops::Index;

#[test]
fn table_holds_one_record_per_segment() {
    let f = FixtureFixture::new();
    f.resident(12);
    let mut lane = laneFixture();
    let table = f.manager.sync_to_vram(&mut lane).unwrap();
    assert_eq!(table.segment_count, 2);
    assert_eq!(table.version, 2);
    assert_eq!(table.segments_addr, 0x2000_0000 + 0x1000);
    let tables = lock(&f.services.tables);
    assert_eq!(tables.len(), 1);
    let bytes = &tables[0];
    assert_eq!(bytes.len(), 80);
    let base = lock(&f.manager.inner.state).records[0].device_base.0;
    assert_eq!(u64_at(bytes, 0), base);
    assert_eq!(u64_at(bytes, 8), 0);
    assert_eq!(u64_at(bytes, 16), SLOT_BYTESFixture);
    assert_eq!(u32_at(bytes, 24), 0);
    assert_eq!(u32_at(bytes, 28), SLOTS_PER_SEGMENT);
    assert_eq!(u32_at(bytes, 32), MAX_TOKENSFixture);
    assert_eq!(u32_at(bytes, 36), 0);
    assert_eq!(u32_at(bytes, 40 + 24), SLOTS_PER_SEGMENT);
    assert_eq!(u32_at(bytes, 40 + 28), SLOTS_PER_SEGMENT);
    assert_ne!(u64_at(bytes, 40), base);
}
