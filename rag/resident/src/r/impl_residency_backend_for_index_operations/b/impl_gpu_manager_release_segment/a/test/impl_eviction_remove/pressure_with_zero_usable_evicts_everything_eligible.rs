use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use std::default::Default;

#[test]
fn pressure_with_zero_usable_evicts_everything_eligible() {
    let fx = FxEviction::new();
    fx.ev.set_budget(TierEviction::Vram, TierBudget::default());
    assert_eq!(fx.ev.relieve_pressure(TierEviction::Vram), EvictionOutcome::default());
    fx.add(1, TierEviction::Vram, 10, 1.0, 0);
    fx.add(2, TierEviction::Vram, 10, 2.0, 0);
    let out = fx.ev.relieve_pressure(TierEviction::Vram);
    assert_eq!(victims(& out), vec![1, 2]);
}
