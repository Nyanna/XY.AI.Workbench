use crate::g::address_map::AddressMap;
use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_table::SegmentTable;
use crate::a::stamp::Stamp;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::wanted::wanted;
use std::iter::Iterator;

#[test]
fn publish_assigns_ascending_ids_and_queues_the_binds() {
    let f = FixtureFixture::new();
    for id in 1..=12 {
        f.put(id, 2, id as f32);
    }
    f.manager.ensure(&wanted(12)).unwrap();
    let published = f.publish_queued();
    assert_eq!(published, vec![SegmentId(0), SegmentId(1)]);
    assert_eq!(f.manager.segment_ids(), published);
    assert_eq!(f.manager.pending_updates(), 12);
    assert_eq!(f.apply(), 12);
    assert_eq!(f.manager.pending_updates(), 0);
    let services = &f.services;
    assert_eq!(services.manifests().current().generation(), 2);
    assert_eq!(services.manifests().current().len(), 2);
    assert_eq!(services.mapping_store().current().len(), 2);
    let table = services.table_swap().current_table().unwrap();
    assert_eq!(table.len(), 2);
    let bytes: u64 = table.segments().iter().map(|r| r.len()).sum();
    assert_eq!(f.manager.resident_bytes(), bytes);
    assert!(services.eviction().contains(EvictKey(0)));
    assert!(services.eviction().contains(EvictKey(1)));
}
