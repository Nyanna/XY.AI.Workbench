use crate::a::claim_error_write::ClaimErrorWrite;
use crate::d::impl_write_state_claim_group::a::invalid_offset::INVALID_OFFSET;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;

#[test]
fn group_with_saturating_total_fails_without_panic() {
    let state = WriteState::new(10);
    let mut out = [0u64; 3];
    state.claim_group(&[u64::MAX, u64::MAX, 5], &mut out).unwrap();
    assert_eq!(out, [INVALID_OFFSET; 3]);
    let s = state.snapshot();
    assert!(s.overflow);
    assert_eq!(s.overflow_min, 0);
    assert!(s.valid_len() <= 10);
}
