use crate::a::slot_id::SlotId;
use crate::a::slot_state::SlotState;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn payload_and_invalid_slot() {
    let r = StagingRing::new(1, 4).unwrap();
    assert_eq!(r.with_payload(SlotId(0), | _ | ()), Err(StagingError::InvalidSlot));
    let s = r.acquire().unwrap();
    r.with_payload(s, |b| b.copy_from_slice(&[1, 2, 3, 4])).unwrap();
    assert!(! r.payload_ptr(s).unwrap().is_null());
    assert_eq!(r.with_payload(SlotId(9), | _ | ()), Err(StagingError::InvalidSlot));
    assert_eq!(r.slot_state(SlotId(9)), None);
    r.release(s).unwrap();
    assert_eq!(r.release(s), Err(StagingError::InvalidSlot));
    let s = r.acquire().unwrap();
    assert_eq!(r.with_payload(s, | b | b.to_vec()).unwrap(), vec![1, 2, 3, 4]);
}
