use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::ops::Index;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn decision_reports_size_floor_of_one_and_tracked_bytes() {
    let fx = FxEviction::new();
    fx.add(1, Ram, 0, 3.0, 0);
    let out = fx.ev.evict_idle(Ram, fx.at(1000));
    assert_eq!(out.decisions.len(), 1);
    assert_eq!(out.decisions[0].size, 1);
    assert_eq!(out.decisions[0].bytes, 0);
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 0);
}
