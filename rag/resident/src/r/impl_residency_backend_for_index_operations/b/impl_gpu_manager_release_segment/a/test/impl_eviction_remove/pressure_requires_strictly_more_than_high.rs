use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fill_pressure_scenario::fill_pressure_scenario;
use std::default::Default;

#[test]
fn pressure_requires_strictly_more_than_high() {
    let fx = FxEviction::new();
    fill_pressure_scenario(&fx);
    assert_eq!(fx.ev.occupancy(TierEviction::Vram), 900);
    let out = fx.ev.relieve_pressure(Vram);
    assert_eq!(out, EvictionOutcome::default());
    assert_eq!(fx.ev.len(), 9);
    assert_eq!(fx.ev.floor(TierEviction::Vram), 0.0);
}
