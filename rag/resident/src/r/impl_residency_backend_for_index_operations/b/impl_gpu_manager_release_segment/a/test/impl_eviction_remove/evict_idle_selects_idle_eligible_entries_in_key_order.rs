use crate::e::abort::Abort;
use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::b::pin_pin::PinPin;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::reasons::reasons;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::mem::drop;

#[test]
fn evict_idle_selects_idle_eligible_entries_in_key_order() {
    let fx = FxEviction::new();
    for id in [5, 3, 9] {
        fx.add(id, Ram, 10, 1.0, 0);
    }
    fx.add(7, Ram, 10, 1.0, 50);
    let summary = TrackSpec {
        summary: true,
        ..fx.spec(4, Ram, 10, 1.0)
    };
    fx.ev.track(EvictKey(4), summary, fx.at(0));
    fx.add(6, Ram, 10, 1.0, 0);
    let pin = fx.ev.pin(EvictKey(6)).unwrap();
    fx.add(8, Vram, 10, 1.0, 0);
    let out = fx.ev.evict_idle(Ram, fx.at(60));
    assert_eq!(victims(& out), vec![3, 5, 9]);
    assert!(reasons(& out).iter().all(| r | * r == EvictReason::Idle));
    assert!(out.skipped.is_empty());
    assert!(out.aborted.is_none());
    for id in [7, 4, 6, 8] {
        assert!(fx.ev.contains(EvictKey(id)), "key {id}");
    }
    for id in [3, 5, 9] {
        assert!(! fx.ev.contains(EvictKey(id)));
        assert!(! fx.in_map(id));
    }
    assert_eq!(fx.ev.deferred_bytes(Ram), 30);
    assert_eq!(fx.ev.floor(Ram), 0.0);
    drop(pin);
}
