use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::entry_at_address::entry_atAddress;
use std::clone::Clone;

#[test]
fn copy_on_write_isolation() {
    let mut m = AddressMap::new(0);
    m.add(entry_atAddress(1, 0, 2)).unwrap();
    let snap = m.clone();
    m.add(entry_atAddress(2, 1024, 2)).unwrap();
    assert_eq!(snap.len(), 1);
    assert_eq!(m.len(), 2);
    let mut s2 = m.successor().unwrap();
    s2.remove(SegmentId(1));
    assert_eq!(m.len(), 2);
    assert_eq!(s2.len(), 1);
}
