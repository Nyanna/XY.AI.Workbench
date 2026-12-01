use crate::a::state_size::STATE_SIZE;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;
use std::ops::IndexMut;

#[test]
fn snapshot_from_image_reads_device_fields() {
    let mut image = [0u8; STATE_SIZE];
    image[0..8].copy_from_slice(&900u64.to_le_bytes());
    image[8..16].copy_from_slice(&640u64.to_le_bytes());
    image[16..24].copy_from_slice(&700u64.to_le_bytes());
    image[24..28].copy_from_slice(&1u32.to_le_bytes());
    let s = WriteState::snapshot_from_image(&image);
    assert_eq!(
        s, StateSnapshot { ptr : 900, overflow_min : 640, capacity : 700, overflow : true
        }
    );
    assert_eq!(s.valid_len(), 640);
}
