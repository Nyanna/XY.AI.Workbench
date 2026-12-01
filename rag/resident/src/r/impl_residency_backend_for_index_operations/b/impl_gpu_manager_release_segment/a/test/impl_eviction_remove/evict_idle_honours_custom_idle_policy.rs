use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::a::eviction_policy::EvictionPolicy;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::time::Duration;

#[test]
fn evict_idle_honours_custom_idle_policy() {
    let fx = FxEviction::new();
    fx.ev
        .set_policy(
            TierEviction::Ram,
            EvictionPolicy {
                idle: Duration::from_secs(5),
                ..EvictionPolicy::ram()
            },
        );
    fx.add(1, TierEviction::Ram, 10, 1.0, 0);
    assert!(fx.ev.evict_idle(TierEviction::Ram, fx.at(4)).decisions.is_empty());
    assert_eq!(fx.ev.evict_idle(TierEviction::Ram, fx.at(5)).decisions.len(), 1);
}
