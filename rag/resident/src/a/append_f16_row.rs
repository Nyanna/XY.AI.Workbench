use half::f16;
use std::iter::Extend;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn append_f16_row(dst: &mut Vec<f32>, bytes: &[u8]) {
    dst.extend(bytes.chunks_exact(2).map(|c| f16::from_le_bytes([c[0], c[1]]).to_f32()));
}
