use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;
use std::default::Default;

#[test]
fn tick_without_work_is_empty() {
    let fx = FxEviction::new();
    fx.add(1, Vram, 10, 1.0, 0);
    fx.add(2, Ram, 10, 1.0, 0);
    assert_eq!(fx.ev.tick(fx.at(1)), EvictionOutcome::default());
}
