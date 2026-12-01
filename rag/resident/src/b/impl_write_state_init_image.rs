use crate::a::no_overflow::NO_OVERFLOW;
use crate::a::state_size::STATE_SIZE;
use crate::a::write_state::WriteState;
use std::ops::IndexMut;

impl WriteState {
    /// Little-endian image of a fresh state, for initialising device memory.
    pub(crate) fn init_image(capacity: u64) -> [u8; STATE_SIZE] {
        let mut image = [0u8; STATE_SIZE];
        image[8..16].copy_from_slice(&NO_OVERFLOW.to_le_bytes());
        image[16..24].copy_from_slice(&capacity.to_le_bytes());
        image
    }
}
