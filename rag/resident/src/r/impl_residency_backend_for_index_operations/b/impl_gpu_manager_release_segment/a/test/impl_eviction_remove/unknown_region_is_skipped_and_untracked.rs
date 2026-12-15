use crate::e::abort::Abort;
use crate::a::arena_kind::ArenaKind;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::generation::Generation;
use crate::h::mapping_store::MappingStore;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::g::table_swap::TableSwap;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn unknown_region_is_skipped_and_untracked() {
    let fx = FxEviction::new();
    let ghost = TrackSpec {
        tier: Ram,
        segment: SegmentId(77),
        region: RegionHandle::new(IndexSegments, 1 << 40, 64, Generation(1))
            .unwrap(),
        size: 50,
        reload_cost: 1.0,
        summary: false,
    };
    fx.ev.track(EvictKey(1), ghost, fx.at(0));
    let real = fx.add(2, Ram, 10, 1.0, 0);
    let table_before = fx.swap.published_epoch();
    let map_before = fx.store.epoch();
    let out = fx.ev.evict_idle(Ram, fx.at(1000));
    assert_eq!(out.skipped, vec![EvictKey(1)]);
    assert_eq!(victims(& out), vec![2]);
    assert!(out.aborted.is_none());
    assert!(! fx.ev.contains(EvictKey(1)));
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 10);
    assert_eq!(fx.swap.published_epoch(), table_before + 1);
    assert_eq!(fx.store.epoch(), map_before + 1);
    assert!(! fx.in_table(& real.region));
}
