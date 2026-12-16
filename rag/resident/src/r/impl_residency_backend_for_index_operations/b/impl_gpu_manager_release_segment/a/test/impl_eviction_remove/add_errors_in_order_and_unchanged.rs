use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::entry_at_address::entry_atAddress;
use std::result::Result::Err;

#[test]
fn add_errors_in_order_and_unchanged() {
    let mut m = AddressMap::new(0);
    assert_eq!(m.add(entry_atAddress(1, 0, 0)), Err(MapError::EmptySegment));
    m.add(entry_atAddress(1, 1024, 2)).unwrap();
    assert_eq!(m.add(entry_atAddress(1, 0, 0)), Err(MapError::EmptySegment));
    assert_eq!(m.add(entry_atAddress(1, 8192, 1)), Err(MapError::DuplicateId(SegmentId(1))));
    assert_eq!(
        m.add(entry_atAddress(2, 1024 + 512, 2)), Err(MapError::Overlap { with : SegmentId(1) })
    );
    assert_eq!(
        m.add(entry_atAddress(2, 512, 2)), Err(MapError::Overlap { with : SegmentId(1) })
    );
    assert_eq!(m.add(entry_atAddress(2, 0, 8)), Err(MapError::Overlap { with : SegmentId(1) }));
    assert_eq!(m.len(), 1);
}
