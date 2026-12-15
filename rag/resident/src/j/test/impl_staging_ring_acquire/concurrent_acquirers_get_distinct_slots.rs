use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;
use std::thread::spawn;

#[test]
fn concurrent_acquirers_get_distinct_slots() {
    let r = Arc::new(StagingRing::new(8, 1).unwrap());
    let hs: Vec<_> = (0..8)
        .map(|_| {
            let r = r.clone();
            spawn(move || r.acquire().unwrap())
        })
        .collect();
    let mut ids: Vec<_> = hs.into_iter().map(|h| h.join().unwrap()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 8);
}
