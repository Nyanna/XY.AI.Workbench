use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::entry_at_address::entry_atAddress;

#[test]
fn epoch_rules() {
    let mut m = AddressMap::new(5);
    m.add(entry_atAddress(1, 0, 1)).unwrap();
    assert_eq!(m.epoch(), 5);
    m.remove(SegmentId(1));
    assert_eq!(m.epoch(), 5);
    assert_eq!(m.successor().unwrap().epoch(), 6);
    assert_eq!(
        AddressMap::new(u64::MAX).successor().unwrap_err(), MapError::EpochOverflow
    );
}
