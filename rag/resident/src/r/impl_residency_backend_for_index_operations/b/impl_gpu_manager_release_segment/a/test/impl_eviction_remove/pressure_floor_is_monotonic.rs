use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::pin::Pin;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use std::mem::drop;

#[test]
fn pressure_floor_is_monotonic() {
    let fx = FxEviction::new();
    fx.ev.set_budget(TierEviction::Vram, TierBudget::new(200, 0, 0));
    fx.add(1, TierEviction::Vram, 100, 50.0, 0);
    fx.add(2, TierEviction::Vram, 100, 10.0, 0);
    let pin = fx.ev.pin(EvictKey(2)).unwrap();
    let out = fx.ev.relieve_pressure(TierEviction::Vram);
    assert_eq!(victims(& out), vec![1]);
    let floor = fx.ev.floor(TierEviction::Vram);
    assert_eq!(floor, 0.5);
    assert_eq!(fx.reclaim_all(), 1);
    drop(pin);
    fx.add(3, TierEviction::Vram, 100, 100.0, 1);
    let low = fx.ev.priority(EvictKey(2)).unwrap();
    assert!(low < floor);
    let out = fx.ev.relieve_pressure(TierEviction::Vram);
    assert_eq!(victims(& out), vec![2]);
    assert_eq!(fx.ev.floor(TierEviction::Vram), floor);
}
