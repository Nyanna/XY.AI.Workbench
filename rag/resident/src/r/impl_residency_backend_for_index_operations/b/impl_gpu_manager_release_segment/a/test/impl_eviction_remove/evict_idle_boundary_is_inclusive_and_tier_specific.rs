use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::tier_eviction::TierEviction::Vram;

#[test]
fn evict_idle_boundary_is_inclusive_and_tier_specific() {
    let fx = FxEviction::new();
    fx.add(1, Vram, 10, 1.0, 0);
    assert!(fx.ev.evict_idle(Vram, fx.at(599)).decisions.is_empty());
    assert!(fx.ev.evict_idle(TierEviction::Ram, fx.at(10_000)).decisions.is_empty());
    let out = fx.ev.evict_idle(Vram, fx.at(600));
    assert_eq!(victims(& out), vec![1]);
}
