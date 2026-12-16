use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_budget::TierBudget;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn victim_order_prefers_low_priority_over_age() {
    let fx = FxEviction::new();
    fx.ev.set_budget(Ram, TierBudget::new(200, 0, 0));
    fx.add(10, Ram, 100, 50.0, 0);
    fx.add(11, Ram, 100, 20.0, 100);
    let out = fx.ev.make_room(Ram, 200).unwrap();
    assert_eq!(victims(& out), vec![11, 10]);
}
