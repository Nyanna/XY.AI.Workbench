use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn evict_idle_with_earlier_now_does_not_panic() {
    let fx = FxEviction::new();
    fx.add(1, Ram, 10, 1.0, 100);
    assert!(fx.ev.evict_idle(TierEviction::Ram, fx.at(0)).decisions.is_empty());
}
