use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::result::Result::Err;

#[test]
fn acquire_still_reports_exhausted_when_all_occupied() {
    let r = StagingRing::new(2, 1).unwrap();
    r.acquire().unwrap();
    r.acquire().unwrap();
    assert_eq!(r.acquire(), Err(StagingError::Exhausted));
}
