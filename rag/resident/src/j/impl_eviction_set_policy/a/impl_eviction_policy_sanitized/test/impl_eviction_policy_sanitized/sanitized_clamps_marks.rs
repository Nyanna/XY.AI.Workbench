use crate::a::eviction_policy::EvictionPolicy;
use crate::a::tier_eviction::TierEviction;
use std::ops::Fn;
use std::time::Duration;
use crate::a::tier_eviction::TierEviction::Vram;

#[test]
fn sanitized_clamps_marks() {
    let idle = Duration::from_secs(1);
    let clamp = |high: f64, low: f64| {
        let p = EvictionPolicy { high, low, idle }.sanitized(Vram);
        (p.high, p.low)
    };
    assert_eq!(clamp(2.0, 5.0), (1.0, 1.0));
    assert_eq!(clamp(- 1.0, - 0.5), (0.0, 0.0));
    assert_eq!(clamp(0.5, 0.8), (0.5, 0.5));
    assert_eq!(clamp(0.5, 0.2), (0.5, 0.2));
    assert_eq!(clamp(0.5, - 0.2), (0.5, 0.0));
    assert_eq!(
        EvictionPolicy { high : 0.5, low : 0.2, idle } .sanitized(TierEviction::Vram).idle, idle
    );
}
