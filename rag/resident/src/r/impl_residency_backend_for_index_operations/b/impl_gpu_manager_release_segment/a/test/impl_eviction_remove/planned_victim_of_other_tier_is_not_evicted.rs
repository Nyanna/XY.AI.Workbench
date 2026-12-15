use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::default::Default;
use crate::a::evict_reason::EvictReason::SpaceNeed;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;

#[test]
fn planned_victim_of_other_tier_is_not_evicted() {
    let fx = FxEviction::new();
    fx.add(1, Vram, 100, 1.0, 0);
    let out = fx.ev.run(Ram, vec![EvictKey(1)], SpaceNeed);
    assert_eq!(out, EvictionOutcome::default());
    assert!(fx.ev.contains(EvictKey(1)));
}
