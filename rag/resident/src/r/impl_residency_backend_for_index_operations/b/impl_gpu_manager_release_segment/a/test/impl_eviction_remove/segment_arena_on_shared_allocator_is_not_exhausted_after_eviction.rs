use crate::g::address_map::AddressMap;
use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::f::entry_address::EntryAddress;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::mib_arenas::MIBArenas;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::a::segment_id::SegmentId;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::entry_at_eviction::entry_atEviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::tier_eviction::TierEviction::Ram;
use std::default::Default;

#[test]
fn segment_arena_on_shared_allocator_is_not_exhausted_after_eviction() {
    
    let fx = FxEviction::new();
    let arena = SegmentArena::new(
            fx.allocators.shared(IndexSegments).unwrap(),
            SegmentArenaConfig::default(),
        )
        .unwrap();
    let seg = arena.allocate(30 * MIBArenas).unwrap();
    let mut table = fx.swap.next_table();
    table.add(seg.region);
    fx.swap.publish(table).unwrap();
    let mut map = fx.store.next().unwrap();
    map.add(entry_atEviction(1)).unwrap();
    fx.store.publish(map).unwrap();
    let spec = TrackSpec {
        tier: Ram,
        segment: SegmentId(1),
        region: seg.region,
        size: 100,
        reload_cost: 10.0,
        summary: false,
    };
    fx.ev.track(EvictKey(1), spec, fx.at(0));
    let out = fx.ev.make_room(Ram, 950).unwrap();
    assert_eq!(victims(& out), vec![1]);
    assert_eq!(fx.reclaim_all(), 1);
    assert!(! fx.is_live(& seg.region));
    fx.allocators
        .allocator(IndexSegments)
        .unwrap()
        .allocate(20 * MIBArenas)
        .unwrap();
    arena.allocate(15 * MIBArenas).unwrap();
    assert_eq!(arena.stats().live_segments, 1);
}
