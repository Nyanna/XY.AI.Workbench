use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::c::track_spec::TrackSpec;
use crate::a::evict_reason::EvictReason::SpaceNeed;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;
use std::default::Default;

#[test]
fn planned_victim_of_other_tier_is_not_evicted() {
    let fx = FxEviction::new();
    fx.add(1, Vram, 100, 1.0, 0);
    let out = fx.ev.run(Ram, vec![EvictKey(1)], SpaceNeed);
    assert_eq!(out, EvictionOutcome::default());
    assert!(fx.ev.contains(EvictKey(1)));
}
