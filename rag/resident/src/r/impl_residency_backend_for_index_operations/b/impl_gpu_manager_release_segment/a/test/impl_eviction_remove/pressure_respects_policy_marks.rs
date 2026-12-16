use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::a::eviction_policy::EvictionPolicy;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::tier_eviction::TierEviction::Ram;
use std::time::Duration;

#[test]
fn pressure_respects_policy_marks() {
    let fx = FxEviction::new();
    fx.ev
        .set_policy(
            Ram,
            EvictionPolicy {
                high: 0.5,
                low: 0.2,
                idle: Duration::from_secs(3600),
            },
        );
    for i in 1..=6u64 {
        fx.add(i, Ram, 100, i as f64, 0);
    }
    let out = fx.ev.relieve_pressure(Ram);
    assert_eq!(victims(& out), vec![1, 2, 3, 4]);
}
