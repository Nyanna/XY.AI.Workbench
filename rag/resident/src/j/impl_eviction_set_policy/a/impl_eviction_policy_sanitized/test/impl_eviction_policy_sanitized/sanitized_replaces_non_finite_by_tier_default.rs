use crate::a::eviction_policy::EvictionPolicy;
use crate::a::tier_eviction::TierEviction;
use std::time::Duration;

#[test]
fn sanitized_replaces_non_finite_by_tier_default() {
    let idle = Duration::from_secs(7);
    let p = EvictionPolicy {
        high: f64::NAN,
        low: f64::INFINITY,
        idle,
    };
    assert_eq!(
        p.sanitized(TierEviction::Vram), EvictionPolicy { high : 0.90, low : 0.75, idle }
    );
    assert_eq!(
        p.sanitized(TierEviction::Ram), EvictionPolicy { high : 0.85, low : 0.70, idle }
    );
    let q = EvictionPolicy {
        high: f64::NEG_INFINITY,
        low: f64::NAN,
        idle,
    };
    assert_eq!(
        q.sanitized(TierEviction::Ram), EvictionPolicy { high : 0.85, low : 0.70, idle }
    );
}
