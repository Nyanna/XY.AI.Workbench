use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::entry_at_address::entry_atAddress;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn adjacent_allowed_and_sorted() {
    let mut m = AddressMap::new(0);
    m.add(entry_atAddress(3, 2048, 2)).unwrap();
    m.add(entry_atAddress(1, 0, 2)).unwrap();
    m.add(entry_atAddress(2, 1024, 2)).unwrap();
    let ids: Vec<u64> = m.segments().iter().map(|e| e.id().0).collect();
    assert_eq!(ids, vec![1, 2, 3]);
    assert_eq!(m.len(), 3);
    assert!(! m.is_empty());
}
