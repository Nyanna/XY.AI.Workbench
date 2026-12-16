use std::thread::spawn;
use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::a::stamp_error::StampError;
use std::clone::Clone;
use std::collections::HashSet;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn concurrent_next_is_unique_and_gapless() {
    let c = Arc::new(StampCounter::new());
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let c = Arc::clone(&c);
            spawn(move || {
                (0..1000).map(|_| c.next().unwrap().0).collect::<Vec<_>>()
            })
        })
        .collect();
    let mut all = HashSet::new();
    for h in handles {
        for v in h.join().unwrap() {
            assert!(all.insert(v));
        }
    }
    assert_eq!(all.len(), 8000);
    assert!((1..= 8000u64).all(| v | all.contains(& v)));
    assert_eq!(c.max_raw(), Some(8000));
}
