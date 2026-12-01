use crate::a::claim_error_write::ClaimErrorWrite;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;

#[test]
fn group_within_capacity_gets_exclusive_prefix_offsets() {
    let state = WriteState::new(100);
    let mut out = [0u64; 5];
    state.claim_group(&[5, 0, 20, 0, 75], &mut out).unwrap();
    assert_eq!(out, [0, 5, 5, 25, 25]);
    let s = state.snapshot();
    assert!(! s.overflow);
    assert_eq!(s.ptr, 100);
    assert_eq!(s.valid_len(), 100);
}
