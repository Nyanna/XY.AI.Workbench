use crate::g::address_map::AddressMap;
use crate::i::eviction::Eviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use crate::a::segment_id::SegmentId;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Ram;
use std::clone::Clone;
use std::result::Result::Err;

#[test]
fn publish_map_retries_after_stale_mapping() {
    let fx = FxEviction::new();
    fx.add(1, Ram, 10, 1.0, 0);
    fx.add(2, Ram, 10, 1.0, 0);
    let mut first = fx.store.next().unwrap();
    assert!(first.remove(SegmentId(1)));
    let mut other = fx.store.next().unwrap();
    assert!(other.remove(SegmentId(2)));
    fx.store.publish(other).unwrap();
    assert!(
        matches!(fx.store.publish(first.clone()), Err(MapError::StaleMapping { .. }))
    );
    fx.ev.publish_map(first, SegmentId(1));
    assert!(! fx.in_map(1));
    assert!(! fx.in_map(2));
}
