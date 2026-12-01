use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::default::Default;

#[test]
fn planned_victim_of_other_tier_is_not_evicted() {
    let fx = FxEviction::new();
    fx.add(1, TierEviction::Vram, 100, 1.0, 0);
    let out = fx.ev.run(TierEviction::Ram, vec![EvictKey(1)], EvictReason::SpaceNeed);
    assert_eq!(out, EvictionOutcome::default());
    assert!(fx.ev.contains(EvictKey(1)));
}
