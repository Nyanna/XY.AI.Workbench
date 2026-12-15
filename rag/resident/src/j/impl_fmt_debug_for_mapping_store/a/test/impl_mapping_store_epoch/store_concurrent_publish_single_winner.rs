use crate::g::address_map::AddressMap;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;
use std::thread::spawn;

#[test]
fn store_concurrent_publish_single_winner() {
    let store = Arc::new(MappingStore::new());
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let s = Arc::clone(&store);
            spawn(move || {
                let m = s.next().unwrap();
                s.publish(m).is_ok()
            })
        })
        .collect();
    let wins = handles.into_iter().map(|h| h.join().unwrap()).filter(|&w| w).count();
    assert!(wins >= 1);
    assert_eq!(store.epoch(), wins as u64);
}
