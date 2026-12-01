use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::entry_at_address::entry_atAddress;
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
