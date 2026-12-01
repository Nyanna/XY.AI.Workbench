use crate::a::claim_error_write::ClaimErrorWrite;
use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::d::impl_write_state_claim_group::a::invalid_offset::INVALID_OFFSET;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;

#[test]
fn group_overflowing_mid_group_keeps_leading_members_valid() {
    let state = WriteState::new(100);
    assert_eq!(state.claim(10), ClaimWrite::Ok { offset : 0 });
    let lens = [30, 30, 40, 10];
    let mut out = [0u64; 4];
    state.claim_group(&lens, &mut out).unwrap();
    assert_eq!(out, [10, 40, INVALID_OFFSET, INVALID_OFFSET]);
    let s = state.snapshot();
    assert!(s.overflow);
    assert_eq!(s.ptr, 120);
    assert_eq!(s.overflow_min, 70);
    assert_eq!(s.valid_len(), 70);
}
