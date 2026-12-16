use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Vram;
use std::option::Option::Some;

#[test]
fn track_after_floor_rise_starts_at_floor() {
    let fx = FxEviction::new();
    fx.ev.set_budget(Vram, TierBudget::new(200, 0, 0));
    fx.add(1, Vram, 100, 50.0, 0);
    fx.add(2, Vram, 100, 90.0, 0);
    fx.ev.relieve_pressure(Vram);
    let floor = fx.ev.floor(Vram);
    fx.add(3, Vram, 100, 10.0, 1);
    assert_eq!(fx.ev.priority(EvictKey(3)), Some(floor + (1.0 * 10.0) / 100.0));
    assert_eq!(fx.ev.floor(TierEviction::Ram), 0.0);
}
