use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn victim_order_ties_break_by_age_then_key() {
    let fx = FxEviction::new();
    fx.add(3, Ram, 100, 0.0, 5);
    fx.add(1, Ram, 100, 0.0, 5);
    fx.add(2, Ram, 100, 0.0, 1);
    let out = fx.ev.make_room(Ram, 1000).unwrap();
    assert_eq!(victims(& out), vec![2, 1, 3]);
}
