use crate::g::address_map::AddressMap;
use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::h::mapping_store::MappingStore;
use crate::c::segment_table::SegmentTable;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;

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
