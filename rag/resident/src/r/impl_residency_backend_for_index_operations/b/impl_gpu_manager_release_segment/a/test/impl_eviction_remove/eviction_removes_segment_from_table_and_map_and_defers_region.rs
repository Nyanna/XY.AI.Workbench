use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::index_id::IndexId;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::g::table_swap::TableSwap;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;

#[test]
fn eviction_removes_segment_from_table_and_map_and_defers_region() {
    let fx = FxEviction::new();
    let spec = fx.add(1, Ram, 100, 10.0, 0);
    fx.ev.touch(EvictKey(1), fx.at(1));
    fx.ev.touch(EvictKey(1), fx.at(2));
    let table_before = fx.swap.published_epoch();
    let map_before = fx.store.epoch();
    let out = fx.ev.evict_idle(Ram, fx.at(1000));
    assert_eq!(
        out.decisions, vec![EvictionDecision { index : IndexId::new("idx"), victim :
        EvictKey(1), segment : SegmentId(1), size : 100, bytes : 100, hits : 3, reason :
        EvictReason::Idle, }]
    );
    assert!(! fx.in_table(& spec.region));
    assert!(! fx.in_map(1));
    let retire = fx.swap.published_epoch();
    assert_eq!(retire, table_before + 1);
    assert_eq!(fx.store.epoch(), map_before + 1);
    assert!(! fx.ev.contains(EvictKey(1)));
    assert_eq!(fx.ev.bytes(TierEviction::Ram), 0);
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 100);
    assert_eq!(fx.ev.occupancy(TierEviction::Ram), 100);
    assert!(fx.is_live(& spec.region));
    assert_eq!(fx.ev.reclaim(retire - 1), 0);
    assert!(fx.is_live(& spec.region));
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 100);
    assert_eq!(fx.ev.reclaim(retire), 1);
    assert!(! fx.is_live(& spec.region));
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 0);
    assert_eq!(fx.ev.occupancy(TierEviction::Ram), 0);
    assert_eq!(fx.ev.reclaim(retire), 0);
    assert_eq!(fx.reclaim_all(), 0);
}
