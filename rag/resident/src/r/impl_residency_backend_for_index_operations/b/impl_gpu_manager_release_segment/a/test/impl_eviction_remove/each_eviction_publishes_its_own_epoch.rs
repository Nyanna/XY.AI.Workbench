use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::b::region_handle::RegionHandle;
use crate::g::table_swap::TableSwap;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn each_eviction_publishes_its_own_epoch() {
    let fx = FxEviction::new();
    let a = fx.add(1, Ram, 10, 1.0, 0);
    let b = fx.add(2, Ram, 10, 1.0, 0);
    let before = fx.swap.published_epoch();
    let out = fx.ev.evict_idle(Ram, fx.at(1000));
    assert_eq!(victims(& out), vec![1, 2]);
    assert_eq!(fx.swap.published_epoch(), before + 2);
    assert_eq!(fx.ev.reclaim(before + 1), 1);
    assert!(! fx.is_live(& a.region));
    assert!(fx.is_live(& b.region));
    assert_eq!(fx.ev.reclaim(before + 2), 1);
    assert!(! fx.is_live(& b.region));
}
