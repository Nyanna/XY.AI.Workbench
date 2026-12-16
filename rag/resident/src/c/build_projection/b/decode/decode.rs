use crate::c::build_projection::a::kind::Kind;
use crate::c::build_projection::b::decode::a::bf16_to_f32_projection::bf16_to_f32Projection;
use crate::c::build_projection::b::decode::a::f16_to_f32_projection::f16_to_f32Projection;
use crate::c::build_projection::a::kind::Kind::Bf16;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn decode(bytes: &[u8], kind: Kind) -> Vec<f32> {
    match kind {
        Kind::F32 => {
            bytes
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect()
        }
        Kind::F16 => {
            bytes
                .chunks_exact(2)
                .map(|c| f16_to_f32Projection(u16::from_le_bytes([c[0], c[1]])))
                .collect()
        }
        Bf16 => {
            bytes
                .chunks_exact(2)
                .map(|c| bf16_to_f32Projection(u16::from_le_bytes([c[0], c[1]])))
                .collect()
        }
    }
}
