use crate::d::impl_write_state_claim::a::claim_write::ClaimWrite;
use crate::a::write_state::WriteState;

#[test]
fn zero_length_claim_succeeds_while_pointer_is_within_capacity() {
    let state = WriteState::new(10);
    assert_eq!(state.claim(0), ClaimWrite::Ok { offset : 0 });
    assert_eq!(state.claim(10), ClaimWrite::Ok { offset : 0 });
    assert_eq!(state.claim(0), ClaimWrite::Ok { offset : 10 });
    assert_eq!(WriteState::new(0).claim(0), ClaimWrite::Ok { offset : 0 });
    assert_eq!(WriteState::new(0).claim(1), ClaimWrite::Invalid);
}
