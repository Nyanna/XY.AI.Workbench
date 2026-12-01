use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;

#[test]
fn make_room_collects_until_bytes_reach_shortfall() {
    let fx = FxEviction::new();
    fx.ev.set_budget(TierEviction::Ram, TierBudget::new(300, 0, 0));
    for i in 1..=3u64 {
        fx.add(i, TierEviction::Ram, 100, i as f64, 0);
    }
    assert_eq!(victims(& fx.ev.make_room(TierEviction::Ram, 250).unwrap()), vec![1, 2, 3]);
}
