use crate::g::address_map::AddressMap;
use crate::f::allocator::Allocator;
use crate::a::entry_id::EntryId;
use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::a::eviction_policy::EvictionPolicy;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::r::impl_residency_backend_for_index_operations::a::gap_report_types::GapReportTypes;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::h::mapping_store::MappingStore;
use crate::g::segment_arena::SegmentArena;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::c::segment_table::SegmentTable;
use crate::b::slot_ref::SlotRef;
use crate::g::table_swap::TableSwap;
use crate::a::tier_eviction::TierEviction;
use std::ops::Add;
use std::time::Duration;
use std::time::Instant;
use crate::a::tier_eviction::TierEviction::Vram;

#[test]
fn idle_segments_are_evicted_and_cleaned_up() {
    let f = FixtureFixture::new();
    f.resident(3);
    f.services
        .eviction()
        .set_policy(
            Vram,
            EvictionPolicy { high: 0.9, low: 0.75, idle: Duration::from_secs(1) },
        );
    let quiet = f.manager.evict_step(Instant::now());
    assert!(quiet.decisions.is_empty());
    assert_eq!(f.manager.segment_count(), 1);
    let outcome = f.manager.evict_step(Instant::now() + Duration::from_secs(60));
    assert_eq!(outcome.decisions.len(), 1);
    assert_eq!(f.manager.segment_count(), 0);
    assert!(f.manager.slot_of(EntryId(1)).is_none());
    assert_eq!(f.services.manifests().current().len(), 0);
    assert!(f.services.table_swap().current_table().unwrap().is_empty());
    assert!(f.services.mapping_store().current().is_empty());
    f.manager.run_gap();
    assert_eq!(f.services.arena().stats().live_segments, 0);
}
