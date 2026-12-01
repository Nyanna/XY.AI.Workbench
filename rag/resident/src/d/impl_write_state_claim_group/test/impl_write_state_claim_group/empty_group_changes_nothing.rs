use crate::a::claim_error_write::ClaimErrorWrite;
use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;

#[test]
fn empty_group_changes_nothing() {
    let state = WriteState::new(50);
    state.claim(7);
    let before = state.snapshot();
    state.claim_group(&[], &mut []).unwrap();
    assert_eq!(state.snapshot(), before);
}
