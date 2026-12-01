use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;

#[test]
fn claim_filling_capacity_exactly_succeeds() {
    let state = WriteState::new(64);
    assert_eq!(state.claim(64), ClaimWrite::Ok { offset : 0 });
    let s = state.snapshot();
    assert!(! s.overflow);
    assert_eq!(s.valid_len(), 64);
    assert_eq!(state.claim(0), ClaimWrite::Ok { offset : 64 });
    assert!(! state.snapshot().overflow);
    assert_eq!(state.claim(1), ClaimWrite::Invalid);
    let s = state.snapshot();
    assert_eq!(s.overflow_min, 64);
    assert_eq!(s.valid_len(), 64);
}
