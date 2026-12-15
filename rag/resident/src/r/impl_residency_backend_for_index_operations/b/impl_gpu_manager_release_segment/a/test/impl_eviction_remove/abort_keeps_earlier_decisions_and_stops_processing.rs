use crate::e::abort::Abort;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::counting_sink::CountingSink;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use std::option::Option::Some;

#[test]
fn abort_keeps_earlier_decisions_and_stops_processing() {
    let fx = FxEviction::new();
    for id in 1..=3 {
        fx.add(id, Ram, 10, 1.0, 0);
    }
    fx.sink.fail_after(1);
    let out = fx.ev.evict_idle(Ram, fx.at(1000));
    assert_eq!(victims(& out), vec![1]);
    assert_eq!(out.aborted.as_ref().map(| a | a.key), Some(EvictKey(2)));
    assert!(! fx.ev.contains(EvictKey(1)));
    assert!(fx.ev.contains(EvictKey(2)));
    assert!(fx.ev.contains(EvictKey(3)));
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 10);
}
