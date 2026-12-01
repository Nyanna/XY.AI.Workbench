use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::pin::Pin;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;

#[test]
fn pin_requires_tracked_key() {
    let fx = FxEviction::new();
    assert!(fx.ev.pin(EvictKey(1)).is_none());
    assert!(! fx.ev.is_pinned(EvictKey(1)));
    fx.add(1, TierEviction::Ram, 10, 1.0, 0);
    let pin = fx.ev.pin(EvictKey(1)).unwrap();
    assert_eq!(* pin.region(), EvictKey(1));
    assert!(fx.ev.is_pinned(EvictKey(1)));
}
