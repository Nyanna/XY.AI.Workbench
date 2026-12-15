use crate::e::abort::Abort;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::b::pin_pin::PinPin;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use std::mem::drop;

#[test]
fn pressure_is_best_effort_when_entries_are_not_eligible() {
    let fx = FxEviction::new();
    fx.ev.set_budget(Vram, TierBudget::new(100, 0, 0));
    fx.add(1, Vram, 80, 1.0, 0);
    let pin = fx.ev.pin(EvictKey(1)).unwrap();
    let summary = TrackSpec {
        summary: true,
        ..fx.spec(2, Vram, 10, 1.0)
    };
    fx.ev.track(EvictKey(2), summary, fx.at(0));
    fx.add(3, Vram, 20, 1.0, 0);
    assert_eq!(fx.ev.occupancy(TierEviction::Vram), 110);
    let out = fx.ev.relieve_pressure(Vram);
    assert_eq!(victims(& out), vec![3]);
    assert!(out.aborted.is_none());
    assert!(fx.ev.contains(EvictKey(1)));
    assert!(fx.ev.contains(EvictKey(2)));
    assert_eq!(fx.ev.occupancy(TierEviction::Vram), 110);
    drop(pin);
}
