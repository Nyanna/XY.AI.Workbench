use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::pin::PinPin;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::mem::drop;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn multiple_pins_all_must_drop() {
    let fx = FxEviction::new();
    fx.add(1, Ram, 10, 1.0, 0);
    let a = fx.ev.pin(EvictKey(1)).unwrap();
    let b = fx.ev.pin(EvictKey(1)).unwrap();
    drop(a);
    assert!(fx.ev.is_pinned(EvictKey(1)));
    assert!(fx.ev.evict_idle(TierEviction::Ram, fx.at(1000)).decisions.is_empty());
    drop(b);
    assert!(! fx.ev.is_pinned(EvictKey(1)));
    assert_eq!(fx.ev.evict_idle(TierEviction::Ram, fx.at(1000)).decisions.len(), 1);
}
