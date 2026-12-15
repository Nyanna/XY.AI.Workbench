use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::region_handle::RegionHandle;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::evict_reason::EvictReason::SpaceNeed;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn planned_victim_removed_meanwhile_is_ignored() {
    let fx = FxEviction::new();
    let spec = fx.add(1, Ram, 100, 1.0, 0);
    fx.add(2, Ram, 100, 2.0, 0);
    fx.ev.remove(EvictKey(1));
    let out = fx
        .ev
        .run(Ram, vec![EvictKey(1), EvictKey(2)], SpaceNeed);
    assert_eq!(victims(& out), vec![2]);
    assert!(out.skipped.is_empty());
    assert!(fx.in_table(& spec.region));
}
