use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Vram;
use std::option::Option::Some;

#[test]
fn touch_counts_hits_and_recomputes_priority() {
    let fx = FxEviction::new();
    fx.add(1, Vram, 10, 10.0, 0);
    let key = EvictKey(1);
    assert!(fx.ev.touch(key, fx.at(5)));
    assert_eq!(fx.ev.hits(key), Some(2));
    assert_eq!(fx.ev.priority(key), Some(0.0 + (2.0 * 10.0) / 10.0));
    assert!(! fx.ev.touch(EvictKey(42), fx.at(5)));
    assert!(! fx.ev.contains(EvictKey(42)));
    assert_eq!(fx.ev.len(), 1);
}
