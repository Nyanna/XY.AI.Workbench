use crate::a::d_type_d::DTypeD;
use crate::d::output_error::OutputError;
use crate::f::write_embeddings::a::encode_f32_slice::encode_f32_slice;
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn encode_f32_keeps_bits() {
    let v = [f32::from_bits(0x7FC0_1234), f32::from_bits(1), -0.0, f32::INFINITY];
    let b = encode_f32_slice(&v, DTypeD::F32).unwrap();
    for (i, x) in v.iter().enumerate() {
        assert_eq!(& b[i * 4..i * 4 + 4], & x.to_bits().to_le_bytes());
    }
}
