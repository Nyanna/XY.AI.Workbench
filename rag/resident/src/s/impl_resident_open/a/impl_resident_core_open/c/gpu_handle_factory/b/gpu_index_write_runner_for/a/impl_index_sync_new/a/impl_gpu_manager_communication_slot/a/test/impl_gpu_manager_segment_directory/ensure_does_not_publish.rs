use crate::g::address_map::AddressMap;
use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::h::mapping_store::MappingStore;
use crate::c::segment_table::SegmentTable;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;

#[test]
fn ensure_does_not_publish() {
    let f = FixtureFixture::new();
    f.put(1, 2, 1.0);
    f.manager.ensure(&set(&[1])).unwrap();
    assert_eq!(f.manager.segment_count(), 0);
    assert!(f.manager.slot_of(EntryId(1)).is_none());
    assert_eq!(f.manager.pending_updates(), 0);
    assert!(f.services.mapping_store().current().is_empty());
    assert!(f.services.table_swap().current_table().is_none());
}
