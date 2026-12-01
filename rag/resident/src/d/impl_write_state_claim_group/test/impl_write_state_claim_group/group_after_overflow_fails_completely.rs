use crate::a::claim_error_write::ClaimErrorWrite;
use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::d::impl_write_state_claim_group::a::invalid_offset::INVALID_OFFSET;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;

#[test]
fn group_after_overflow_fails_completely() {
    let state = WriteState::new(10);
    assert_eq!(state.claim(11), ClaimWrite::Invalid);
    let mut out = [0u64; 2];
    state.claim_group(&[1, 2], &mut out).unwrap();
    assert_eq!(out, [INVALID_OFFSET; 2]);
    assert_eq!(state.snapshot().overflow_min, 0);
}
