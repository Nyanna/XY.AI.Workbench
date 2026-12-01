use crate::a::claim_error_write::ClaimErrorWrite;
use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;
use std::string::ToString;

#[test]
fn group_length_mismatch_leaves_state_unchanged() {
    let state = WriteState::new(50);
    state.claim(7);
    let before = state.snapshot();
    let mut out = [123u64; 2];
    let err = state.claim_group(&[1, 2, 3], &mut out).unwrap_err();
    assert_eq!(err, ClaimErrorWrite::LengthMismatch { lens : 3, out : 2 });
    assert_eq!(out, [123, 123]);
    assert_eq!(state.snapshot(), before);
    assert!(err.to_string().contains('3'));
}
