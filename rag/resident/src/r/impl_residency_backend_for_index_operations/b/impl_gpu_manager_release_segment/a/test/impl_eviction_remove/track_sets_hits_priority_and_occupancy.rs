use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn track_sets_hits_priority_and_occupancy() {
    let fx = FxEviction::new();
    fx.add(1, Vram, 100, 50.0, 0);
    let key = EvictKey(1);
    assert!(fx.ev.contains(key));
    assert_eq!(fx.ev.hits(key), Some(1));
    assert_eq!(fx.ev.priority(key), Some(0.0 + (1.0 * 50.0) / 100.0));
    assert_eq!(fx.ev.len(), 1);
    assert_eq!(fx.ev.len_tier(TierEviction::Vram), 1);
    assert_eq!(fx.ev.len_tier(TierEviction::Ram), 0);
    assert_eq!(fx.ev.bytes(TierEviction::Vram), 100);
    assert_eq!(fx.ev.bytes(TierEviction::Ram), 0);
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Vram), 0);
    assert_eq!(fx.ev.occupancy(TierEviction::Vram), 100);
    assert!(! fx.ev.is_empty());
    assert_eq!(fx.ev.hits(EvictKey(99)), None);
    assert_eq!(fx.ev.priority(EvictKey(99)), None);
}
