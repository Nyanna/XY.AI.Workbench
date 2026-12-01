use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::entry_at_address::entry_atAddress;

#[test]
fn remove_behaviour() {
    let mut m = AddressMap::new(0);
    m.add(entry_atAddress(1, 0, 2)).unwrap();
    m.add(entry_atAddress(2, 1024, 2)).unwrap();
    assert!(m.remove(SegmentId(1)));
    assert!(! m.remove(SegmentId(1)));
    assert_eq!(m.len(), 1);
    assert!(m.lookup(0).is_none());
}
