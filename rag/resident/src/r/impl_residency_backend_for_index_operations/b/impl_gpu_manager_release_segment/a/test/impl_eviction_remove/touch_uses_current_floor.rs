use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use std::option::Option::Some;

#[test]
fn touch_uses_current_floor() {
    let fx = FxEviction::new();
    fx.ev.set_budget(TierEviction::Vram, TierBudget::new(200, 0, 0));
    fx.add(1, TierEviction::Vram, 100, 50.0, 0);
    fx.add(2, TierEviction::Vram, 100, 90.0, 0);
    let out = fx.ev.relieve_pressure(TierEviction::Vram);
    assert_eq!(victims(& out), vec![1]);
    let floor = fx.ev.floor(TierEviction::Vram);
    assert!(floor > 0.0);
    assert!(fx.ev.touch(EvictKey(2), fx.at(1)));
    assert_eq!(fx.ev.priority(EvictKey(2)), Some(floor + (2.0 * 90.0) / 100.0));
}
