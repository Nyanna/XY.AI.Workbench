use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::entry_at_address::entry_atAddress;

#[test]
fn lookup_and_get() {
    let mut m = AddressMap::new(0);
    m.add(entry_atAddress(1, 1024, 2)).unwrap();
    m.add(entry_atAddress(2, 4096, 2)).unwrap();
    assert!(m.lookup(1023).is_none());
    assert_eq!(m.lookup(1024).unwrap().id(), SegmentId(1));
    assert_eq!(m.lookup(2047).unwrap().id(), SegmentId(1));
    assert!(m.lookup(2048).is_none());
    assert_eq!(m.lookup(4096 + 1023).unwrap().id(), SegmentId(2));
    assert!(m.lookup(u64::MAX).is_none());
    assert!(m.get(SegmentId(2)).is_some());
    assert!(m.get(SegmentId(9)).is_none());
}
