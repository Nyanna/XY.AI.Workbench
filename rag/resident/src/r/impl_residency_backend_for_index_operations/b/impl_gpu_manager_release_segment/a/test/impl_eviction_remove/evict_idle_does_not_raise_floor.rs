use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn evict_idle_does_not_raise_floor() {
    let fx = FxEviction::new();
    fx.add(1, Ram, 10, 100.0, 0);
    assert!(fx.ev.priority(EvictKey(1)).unwrap() > 0.0);
    fx.ev.evict_idle(Ram, fx.at(1000));
    assert_eq!(fx.ev.floor(Ram), 0.0);
    assert_eq!(fx.ev.floor(TierEviction::Vram), 0.0);
}
