use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::b::pin_pin::PinPin;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn pin_requires_tracked_key() {
    let fx = FxEviction::new();
    assert!(fx.ev.pin(EvictKey(1)).is_none());
    assert!(! fx.ev.is_pinned(EvictKey(1)));
    fx.add(1, Ram, 10, 1.0, 0);
    let pin = fx.ev.pin(EvictKey(1)).unwrap();
    assert_eq!(* pin.region(), EvictKey(1));
    assert!(fx.ev.is_pinned(EvictKey(1)));
}
