use crate::g::address_map::AddressMap;
use crate::f::allocator::Allocator;
use crate::f::entry_address::EntryAddress;
use crate::a::entry_id::EntryId;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::r::impl_residency_backend_for_index_operations::a::gap_report_types::GapReportTypes;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;
use crate::r::impl_residency_backend_for_index_operations::a::released_segment::ReleasedSegment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_id::SegmentId;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::c::segment_table::SegmentTable;
use crate::b::slot_ref::SlotRef;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::ids_lifecycle::idsLifecycle;

#[test]
fn release_removes_the_segment_everywhere() {
    let f = FixtureFixture::new();
    f.resident(3);
    let region = f.services.table_swap().current_table().unwrap().segments()[0];
    let released = f.manager.release_segment(SegmentId(0)).unwrap();
    assert_eq!(released.id, SegmentId(0));
    assert_eq!(released.region, region);
    assert_eq!(idsLifecycle(&released.cleared), vec![1, 2, 3]);
    assert_eq!(f.manager.segment_count(), 0);
    assert!(f.manager.slot_of(EntryId(1)).is_none());
    assert!(f.services.mapping_store().current().get(SegmentId(0)).is_none());
    assert!(f.services.table_swap().current_table().unwrap().is_empty());
    assert_eq!(f.services.manifests().current().len(), 0);
    assert_eq!(f.services.manifests().current().generation(), 2);
    assert!(!f.services.eviction().contains(EvictKey(0)));
    assert_eq!(f.manager.resident_bytes(), 0);
    let gap = f.manager.run_gap();
    assert!(gap.reclaimed >= 1);
    assert_eq!(f.services.arena().stats().live_segments, 0);
}
