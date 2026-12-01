use crate::g::address_map::AddressMap;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use std::string::ToString;

#[test]
fn store_publish_rejects_stale() {
    let store = MappingStore::new();
    let a = store.next().unwrap();
    let b = store.next().unwrap();
    store.publish(a).unwrap();
    assert_eq!(
        store.publish(b).unwrap_err(), MapError::StaleMapping { base : 0, published : 1 }
    );
    assert_eq!(
        store.publish(AddressMap::new(5)).unwrap_err(), MapError::StaleMapping { base :
        4, published : 1 }
    );
    assert_eq!(
        store.publish(AddressMap::new(0)).unwrap_err(), MapError::StaleMapping { base :
        0, published : 1 }
    );
    assert_eq!(store.epoch(), 1);
    assert_eq!(
        MapError::StaleMapping { base : 0, published : 1 } .to_string(), "stale Mapping"
    );
}
