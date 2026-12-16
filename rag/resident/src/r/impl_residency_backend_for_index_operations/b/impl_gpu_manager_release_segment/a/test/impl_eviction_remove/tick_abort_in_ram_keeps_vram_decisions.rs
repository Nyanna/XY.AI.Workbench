use crate::e::abort::Abort;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::counting_sink::CountingSink;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;
use std::option::Option::Some;

#[test]
fn tick_abort_in_ram_keeps_vram_decisions() {
    let fx = FxEviction::new();
    fx.add(1, Vram, 10, 1.0, 0);
    fx.add(3, Ram, 10, 1.0, 0);
    fx.sink.fail_after(1);
    let out = fx.ev.tick(fx.at(10_000));
    assert_eq!(victims(& out), vec![1]);
    assert_eq!(out.aborted.as_ref().map(| a | a.key), Some(EvictKey(3)));
}
