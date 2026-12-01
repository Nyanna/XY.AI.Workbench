use crate::a::state_size::STATE_SIZE;
use crate::a::state_snapshot::StateSnapshot;
use crate::a::write_state::WriteState;
use std::ops::Index;

impl WriteState {
    /// Reads an image copied back from the device.
    pub(crate) fn snapshot_from_image(image: &[u8; STATE_SIZE]) -> StateSnapshot {
        let mut flag = [0u8; 4];
        flag.copy_from_slice(&image[24..28]);
        StateSnapshot {
            ptr: le_u64(image, 0),
            overflow_min: le_u64(image, 8),
            capacity: le_u64(image, 16),
            overflow: u32::from_le_bytes(flag) != 0,
        }
    }
}

pub(crate) fn le_u64(image: &[u8; STATE_SIZE], at: usize) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&image[at..at + 8]);
    u64::from_le_bytes(bytes)
}
