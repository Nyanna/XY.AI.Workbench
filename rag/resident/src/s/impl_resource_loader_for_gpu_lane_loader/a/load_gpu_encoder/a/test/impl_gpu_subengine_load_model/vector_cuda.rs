use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn vectorCuda(id: u64) -> Vec<u8> {
    (0..8).flat_map(|i| (id as f32 * 10.0 + i as f32).to_le_bytes()).collect()
}
