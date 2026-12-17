use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn f32_bytesProjection(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}
