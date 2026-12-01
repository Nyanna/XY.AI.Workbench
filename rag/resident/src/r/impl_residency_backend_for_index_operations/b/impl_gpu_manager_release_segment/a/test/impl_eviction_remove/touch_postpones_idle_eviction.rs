use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;

#[test]
fn touch_postpones_idle_eviction() {
    let fx = FxEviction::new();
    fx.add(1, TierEviction::Ram, 10, 1.0, 0);
    assert!(fx.ev.touch(EvictKey(1), fx.at(100)));
    assert!(fx.ev.evict_idle(TierEviction::Ram, fx.at(120)).decisions.is_empty());
    let out = fx.ev.evict_idle(TierEviction::Ram, fx.at(160));
    assert_eq!(victims(& out), vec![1]);
}
