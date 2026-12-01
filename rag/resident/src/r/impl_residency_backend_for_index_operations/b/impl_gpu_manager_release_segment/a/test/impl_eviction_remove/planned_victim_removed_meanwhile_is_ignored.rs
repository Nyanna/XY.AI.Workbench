use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::region_handle::RegionHandle;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;

#[test]
fn planned_victim_removed_meanwhile_is_ignored() {
    let fx = FxEviction::new();
    let spec = fx.add(1, TierEviction::Ram, 100, 1.0, 0);
    fx.add(2, TierEviction::Ram, 100, 2.0, 0);
    fx.ev.remove(EvictKey(1));
    let out = fx
        .ev
        .run(TierEviction::Ram, vec![EvictKey(1), EvictKey(2)], EvictReason::SpaceNeed);
    assert_eq!(victims(& out), vec![2]);
    assert!(out.skipped.is_empty());
    assert!(fx.in_table(& spec.region));
}
