use crate::i::eviction::Eviction;
use crate::a::eviction_policy::EvictionPolicy;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use std::time::Duration;

#[test]
fn policy_defaultsEviction() {
    assert_eq!(
        EvictionPolicy::vram(), EvictionPolicy { high : 0.90, low : 0.75, idle :
        Duration::from_secs(600) }
    );
    assert_eq!(
        EvictionPolicy::ram(), EvictionPolicy { high : 0.85, low : 0.70, idle :
        Duration::from_secs(60) }
    );
    let fx = FxEviction::new();
    assert_eq!(fx.ev.policy(TierEviction::Vram), EvictionPolicy::vram());
    assert_eq!(fx.ev.policy(TierEviction::Ram), EvictionPolicy::ram());
}
