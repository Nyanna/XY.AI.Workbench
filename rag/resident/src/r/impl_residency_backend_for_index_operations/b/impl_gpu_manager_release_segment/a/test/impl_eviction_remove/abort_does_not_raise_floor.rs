use crate::e::abort::Abort;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::a::counting_sink::CountingSink;
use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn abort_does_not_raise_floor() {
    let fx = FxEviction::new();
    fx.add(1, Ram, 100, 90.0, 0);
    fx.sink.fail_after(0);
    let out = fx.ev.make_room(Ram, 1000).unwrap();
    assert!(out.aborted.is_some());
    assert_eq!(fx.ev.floor(TierEviction::Ram), 0.0);
}
