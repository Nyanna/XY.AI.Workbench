use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::entry_at_address::entry_atAddress;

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
