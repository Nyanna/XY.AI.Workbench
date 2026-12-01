use crate::g::address_map::AddressMap;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::g::table_swap::TableSwap;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;

#[test]
fn segment_only_in_table_leaves_map_untouched() {
    let fx = FxEviction::new();
    let spec = fx.add(1, TierEviction::Ram, 10, 1.0, 0);
    let mut map = fx.store.next().unwrap();
    assert!(map.remove(SegmentId(1)));
    fx.store.publish(map).unwrap();
    let map_epoch = fx.store.epoch();
    let table_before = fx.swap.published_epoch();
    let out = fx.ev.evict_idle(TierEviction::Ram, fx.at(1000));
    assert_eq!(victims(& out), vec![1]);
    assert_eq!(fx.store.epoch(), map_epoch);
    assert_eq!(fx.swap.published_epoch(), table_before + 1);
    assert!(! fx.in_table(& spec.region));
}
