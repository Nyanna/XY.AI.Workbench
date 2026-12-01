use crate::a::no_overflow::NO_OVERFLOW;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;
use std::ops::Index;

#[test]
fn init_image_and_snapshot_from_image_agree_with_new() {
    let image = WriteState::init_image(1234);
    assert_eq!(& image[0..8], & 0u64.to_le_bytes());
    assert_eq!(& image[8..16], & u64::MAX.to_le_bytes());
    assert_eq!(& image[16..24], & 1234u64.to_le_bytes());
    assert_eq!(& image[24..32], & [0u8; 8]);
    let from_image = WriteState::snapshot_from_image(&image);
    assert_eq!(from_image, WriteState::new(1234).snapshot());
    assert_eq!(
        from_image, StateSnapshot { ptr : 0, overflow_min : NO_OVERFLOW, capacity : 1234,
        overflow : false }
    );
}
