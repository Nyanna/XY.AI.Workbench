use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;

#[test]
fn pointer_wrap_is_overflow_and_valid_len_stays_bounded() {
    let state = WriteState::new(10);
    assert_eq!(state.claim(u64::MAX), ClaimWrite::Invalid);
    assert_eq!(state.snapshot().ptr, u64::MAX);
    assert_eq!(state.claim(1), ClaimWrite::Invalid);
    let s = state.snapshot();
    assert_eq!(s.ptr, 0);
    assert!(s.overflow);
    assert_eq!(s.overflow_min, 0);
    assert!(s.valid_len() <= s.capacity);
}
