use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::h::mapping_store::MappingStore;
use crate::b::pin_pin::PinPin;
use crate::b::region_handle::RegionHandle;
use crate::g::table_swap::TableSwap;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::mem::drop;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn remove_only_stops_tracking() {
    let fx = FxEviction::new();
    let spec = fx.add(1, Ram, 100, 1.0, 0);
    let table_epoch = fx.swap.published_epoch();
    let map_epoch = fx.store.epoch();
    let pin = fx.ev.pin(EvictKey(1)).unwrap();
    assert_eq!(fx.ev.remove(EvictKey(1)), Some(100));
    assert_eq!(fx.ev.remove(EvictKey(1)), None);
    drop(pin);
    assert!(! fx.ev.contains(EvictKey(1)));
    assert_eq!(fx.ev.occupancy(TierEviction::Ram), 0);
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 0);
    assert_eq!(fx.swap.published_epoch(), table_epoch);
    assert_eq!(fx.store.epoch(), map_epoch);
    assert!(fx.in_table(& spec.region));
    assert!(fx.in_map(1));
    assert!(fx.is_live(& spec.region));
    assert_eq!(fx.reclaim_all(), 0);
    assert!(fx.is_live(& spec.region));
}
