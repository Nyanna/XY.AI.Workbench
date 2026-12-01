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
use std::default::Default;
use std::result::Result::Ok;

#[test]
fn make_room_counts_deferred_bytes_until_reclaim() {
    let fx = FxEviction::new();
    fx.ev.set_budget(TierEviction::Ram, TierBudget::new(300, 0, 0));
    for i in 1..=3u64 {
        fx.add(i, TierEviction::Ram, 100, i as f64, 0);
    }
    let first = fx.ev.make_room(TierEviction::Ram, 100).unwrap();
    assert_eq!(victims(& first), vec![1]);
    assert_eq!(fx.ev.occupancy(TierEviction::Ram), 300);
    let second = fx.ev.make_room(TierEviction::Ram, 100).unwrap();
    assert_eq!(victims(& second), vec![2]);
    assert_eq!(fx.reclaim_all(), 2);
    assert_eq!(fx.ev.occupancy(TierEviction::Ram), 100);
    assert_eq!(fx.ev.make_room(TierEviction::Ram, 200), Ok(EvictionOutcome::default()));
}
