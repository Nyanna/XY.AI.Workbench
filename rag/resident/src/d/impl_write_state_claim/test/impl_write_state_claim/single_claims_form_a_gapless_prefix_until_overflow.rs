use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;

#[test]
fn single_claims_form_a_gapless_prefix_until_overflow() {
    let state = WriteState::new(100);
    assert_eq!(state.claim(30), ClaimWrite::Ok { offset : 0 });
    assert_eq!(state.claim(30), ClaimWrite::Ok { offset : 30 });
    assert_eq!(state.claim(30), ClaimWrite::Ok { offset : 60 });
    assert!(! state.snapshot().overflow);
    assert_eq!(state.claim(20), ClaimWrite::Invalid);
    assert_eq!(state.claim(5), ClaimWrite::Invalid);
    assert_eq!(state.claim(0), ClaimWrite::Invalid);
    let s = state.snapshot();
    assert!(s.overflow);
    assert_eq!(s.ptr, 115);
    assert_eq!(s.overflow_min, 90);
    assert_eq!(s.valid_len(), 90);
}
