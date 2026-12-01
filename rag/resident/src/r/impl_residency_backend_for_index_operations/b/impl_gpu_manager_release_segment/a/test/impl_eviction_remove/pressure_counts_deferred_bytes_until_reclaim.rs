use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fill_pressure_scenario::fill_pressure_scenario;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;

#[test]
fn pressure_counts_deferred_bytes_until_reclaim() {
    let fx = FxEviction::new();
    fill_pressure_scenario(&fx);
    fx.add(10, TierEviction::Vram, 1, 0.0, 0);
    let first = fx.ev.relieve_pressure(TierEviction::Vram);
    assert_eq!(victims(& first), vec![10, 1, 2]);
    let second = fx.ev.relieve_pressure(TierEviction::Vram);
    assert_eq!(victims(& second), vec![3, 4]);
    assert_eq!(fx.reclaim_all(), 5);
    assert_eq!(fx.ev.occupancy(TierEviction::Vram), 500);
}
