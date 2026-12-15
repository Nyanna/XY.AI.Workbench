use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::pin::PinPin;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use std::mem::drop;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn retrack_keeps_live_pins() {
    let fx = FxEviction::new();
    let spec = fx.add(1, Ram, 100, 10.0, 0);
    let key = EvictKey(1);
    let pin = fx.ev.pin(key).unwrap();
    fx.ev.track(key, spec, fx.at(1));
    assert!(fx.ev.is_pinned(key));
    let out = fx.ev.evict_idle(Ram, fx.at(10_000));
    assert!(out.decisions.is_empty());
    assert!(fx.ev.contains(key));
    drop(pin);
    assert!(! fx.ev.is_pinned(key));
    let out = fx.ev.evict_idle(Ram, fx.at(10_000));
    assert_eq!(victims(& out), vec![1]);
}
