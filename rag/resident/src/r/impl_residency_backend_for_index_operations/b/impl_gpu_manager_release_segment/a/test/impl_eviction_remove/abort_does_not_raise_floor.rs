use crate::e::abort::Abort;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::counting_sink::CountingSink;
use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;

#[test]
fn abort_does_not_raise_floor() {
    let fx = FxEviction::new();
    fx.add(1, Ram, 100, 90.0, 0);
    fx.sink.fail_after(0);
    let out = fx.ev.make_room(Ram, 1000).unwrap();
    assert!(out.aborted.is_some());
    assert_eq!(fx.ev.floor(TierEviction::Ram), 0.0);
}
