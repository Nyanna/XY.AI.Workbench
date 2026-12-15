use crate::i::eviction::Eviction;
use crate::a::eviction_policy::EvictionPolicy;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use std::time::Duration;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn set_policy_stores_sanitized_policy_per_tier() {
    let fx = FxEviction::new();
    let raw = EvictionPolicy {
        high: f64::NAN,
        low: 7.0,
        idle: Duration::from_secs(5),
    };
    fx.ev.set_policy(Ram, raw);
    assert_eq!(fx.ev.policy(TierEviction::Ram), raw.sanitized(TierEviction::Ram));
    assert_eq!(fx.ev.policy(TierEviction::Ram).high, 0.85);
    assert_eq!(fx.ev.policy(TierEviction::Ram).low, 0.85);
    assert_eq!(fx.ev.policy(TierEviction::Vram), EvictionPolicy::vram());
}
