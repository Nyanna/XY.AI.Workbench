use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;
use std::sync::atomic::Ordering;

#[test]
fn reset_restores_the_initial_state() {
    let mut state = WriteState::new(8);
    state.claim(5);
    state.claim(5);
    assert!(state.snapshot().overflow);
    state.reset();
    assert_eq!(state.snapshot(), WriteState::new(8).snapshot());
    assert_eq!(state.logged.load(Ordering::Relaxed), 0);
    assert_eq!(state.claim(8), ClaimWrite::Ok { offset : 0 });
}
