use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::entry_at_address::entry_atAddress;
use std::default::Default;

#[test]
fn store_publish_flow() {
    let store = MappingStore::default();
    assert_eq!(store.epoch(), 0);
    assert!(store.current().is_empty());
    let mut n = store.next().unwrap();
    n.add(entry_atAddress(1, 0, 2)).unwrap();
    let old = store.snapshot(0).unwrap();
    assert_eq!(store.publish(n).unwrap(), 1);
    assert_eq!(store.epoch(), 1);
    assert!(old.is_empty());
    assert_eq!(store.snapshot(1).unwrap().len(), 1);
    assert_eq!(
        store.snapshot(0).unwrap_err(), MapError::StaleMapping { base : 0, published : 1
        }
    );
}
