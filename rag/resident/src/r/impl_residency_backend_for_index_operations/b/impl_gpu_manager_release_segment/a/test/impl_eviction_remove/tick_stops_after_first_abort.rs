use crate::e::abort::Abort;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::a::counting_sink::CountingSink;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::option::Option::Some;

#[test]
fn tick_stops_after_first_abort() {
    let fx = FxEviction::new();
    fx.add(1, TierEviction::Vram, 10, 1.0, 0);
    fx.add(3, TierEviction::Ram, 10, 1.0, 0);
    fx.sink.fail_after(0);
    let out = fx.ev.tick(fx.at(10_000));
    assert!(out.decisions.is_empty());
    assert_eq!(out.aborted.as_ref().map(| a | a.key), Some(EvictKey(1)));
    assert!(fx.ev.contains(EvictKey(1)));
    assert!(fx.ev.contains(EvictKey(3)));
}
