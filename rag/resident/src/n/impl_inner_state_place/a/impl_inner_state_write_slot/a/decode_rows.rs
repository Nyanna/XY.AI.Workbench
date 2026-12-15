use crate::a::d_type::DType;
use std::iter::Iterator;
use std::vec::Vec;
use half::bf16;
use half::f16;

pub(crate) fn decode_rows(dtype: DType, bytes: &[u8]) -> Vec<f32> {
    match dtype {
        DType::F16 => {
            bytes
                .chunks_exact(2)
                .map(|c| f16::from_le_bytes([c[0], c[1]]).to_f32())
                .collect()
        }
        DType::BF16 => {
            bytes
                .chunks_exact(2)
                .map(|c| bf16::from_le_bytes([c[0], c[1]]).to_f32())
                .collect()
        }
        _ => {
            bytes
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect()
        }
    }
}

#[cfg(test)]
#[path = "test/decode_rows.rs"]
mod tests;
