use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fill_pressure_scenario::fill_pressure_scenario;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::reasons::reasons;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use std::cmp::PartialEq;
use std::default::Default;
use std::iter::Iterator;

#[test]
fn pressure_evicts_lowest_priority_until_low_watermark() {
    let fx = FxEviction::new();
    fill_pressure_scenario(&fx);
    fx.add(10, TierEviction::Vram, 1, 0.0, 0);
    assert_eq!(fx.ev.occupancy(TierEviction::Vram), 901);
    let p2 = fx.ev.priority(EvictKey(2)).unwrap();
    let out = fx.ev.relieve_pressure(TierEviction::Vram);
    assert_eq!(victims(& out), vec![10, 1, 2]);
    assert!(reasons(& out).iter().all(| r | * r == EvictReason::Pressure));
    assert_eq!(fx.ev.floor(TierEviction::Vram), p2);
    assert_eq!(fx.ev.floor(TierEviction::Ram), 0.0);
    assert_eq!(fx.ev.occupancy(TierEviction::Vram), 901);
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Vram), 201);
    assert_eq!(fx.ev.bytes(TierEviction::Vram), 700);
    assert_eq!(fx.reclaim_all(), 3);
    assert_eq!(fx.ev.occupancy(TierEviction::Vram), 700);
    assert_eq!(fx.ev.relieve_pressure(TierEviction::Vram), EvictionOutcome::default());
}
