use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn segment_only_in_map_uses_published_epoch() {
    let fx = FxEviction::new();
    let spec = fx.add(1, Ram, 10, 1.0, 0);
    let mut table = fx.swap.next_table();
    assert!(table.remove(& spec.region));
    fx.swap.publish(table).unwrap();
    let table_epoch = fx.swap.published_epoch();
    let map_before = fx.store.epoch();
    let out = fx.ev.evict_idle(Ram, fx.at(1000));
    assert_eq!(victims(& out), vec![1]);
    assert_eq!(fx.swap.published_epoch(), table_epoch);
    assert_eq!(fx.store.epoch(), map_before + 1);
    assert!(! fx.in_map(1));
    assert_eq!(fx.ev.reclaim(table_epoch), 1);
    assert!(! fx.is_live(& spec.region));
}
