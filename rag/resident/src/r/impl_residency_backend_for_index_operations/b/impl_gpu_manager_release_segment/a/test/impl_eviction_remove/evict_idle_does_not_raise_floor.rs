use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;

#[test]
fn evict_idle_does_not_raise_floor() {
    let fx = FxEviction::new();
    fx.add(1, TierEviction::Ram, 10, 100.0, 0);
    assert!(fx.ev.priority(EvictKey(1)).unwrap() > 0.0);
    fx.ev.evict_idle(TierEviction::Ram, fx.at(1000));
    assert_eq!(fx.ev.floor(TierEviction::Ram), 0.0);
    assert_eq!(fx.ev.floor(TierEviction::Vram), 0.0);
}
