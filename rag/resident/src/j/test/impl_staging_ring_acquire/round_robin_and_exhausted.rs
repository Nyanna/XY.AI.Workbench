use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::iter::Iterator;
use std::result::Result::Err;
use std::vec::Vec;

#[test]
fn round_robin_and_exhausted() {
    let r = StagingRing::new(3, 4).unwrap();
    let ids: Vec<_> = (0..3).map(|_| r.acquire().unwrap()).collect();
    assert_eq!(ids, vec![SlotId(0), SlotId(1), SlotId(2)]);
    assert_eq!(r.acquire(), Err(StagingError::Exhausted));
    r.release(SlotId(1)).unwrap();
    assert_eq!(r.acquire(), Err(StagingError::Exhausted));
    r.release(SlotId(0)).unwrap();
    assert_eq!(r.acquire().unwrap(), SlotId(0));
}
