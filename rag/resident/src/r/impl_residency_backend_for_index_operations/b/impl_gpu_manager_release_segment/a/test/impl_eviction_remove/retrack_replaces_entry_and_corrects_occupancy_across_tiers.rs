use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::option::Option::Some;

#[test]
fn retrack_replaces_entry_and_corrects_occupancy_across_tiers() {
    let fx = FxEviction::new();
    let spec = fx.add(1, Vram, 100, 10.0, 0);
    let key = EvictKey(1);
    for s in 1..=3 {
        assert!(fx.ev.touch(key, fx.at(s)));
    }
    assert_eq!(fx.ev.hits(key), Some(4));
    fx.ev
        .track(
            key,
            TrackSpec {
                tier: Ram,
                size: 40,
                reload_cost: 20.0,
                ..spec
            },
            fx.at(10),
        );
    assert_eq!(fx.ev.hits(key), Some(1));
    assert_eq!(fx.ev.priority(key), Some(0.0 + (1.0 * 20.0) / 40.0));
    assert_eq!(fx.ev.len(), 1);
    assert_eq!(fx.ev.len_tier(TierEviction::Vram), 0);
    assert_eq!(fx.ev.len_tier(TierEviction::Ram), 1);
    assert_eq!(fx.ev.bytes(TierEviction::Vram), 0);
    assert_eq!(fx.ev.bytes(TierEviction::Ram), 40);
    assert_eq!(fx.ev.occupancy(TierEviction::Vram), 0);
}
