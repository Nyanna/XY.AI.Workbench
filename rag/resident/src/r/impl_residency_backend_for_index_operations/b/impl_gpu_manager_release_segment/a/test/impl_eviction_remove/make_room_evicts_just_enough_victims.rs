use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::reasons::reasons;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn make_room_evicts_just_enough_victims() {
    let fx = FxEviction::new();
    for i in 1..=3u64 {
        fx.add(i, Ram, 100, (i * 10) as f64, 0);
    }
    let p1 = fx.ev.priority(EvictKey(1)).unwrap();
    let out = fx.ev.make_room(Ram, 800).unwrap();
    assert_eq!(victims(& out), vec![1]);
    assert_eq!(reasons(& out), vec![EvictReason::SpaceNeed]);
    assert_eq!(fx.ev.floor(Ram), p1);
    assert_eq!(fx.ev.floor(TierEviction::Vram), 0.0);
    assert_eq!(fx.ev.len(), 2);
}
