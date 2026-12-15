use crate::a::d_type_d::DTypeD;
use crate::d::output_error::OutputError;
use crate::f::write_embeddings::a::encode_f32_slice::encode_f32_slice;
use std::ops::Index;

#[test]
fn encode_is_little_endian_and_sized() {
    let v = [1.0f32, -2.5, 0.0];
    let f32b = encode_f32_slice(&v, DTypeD::F32).unwrap();
    assert_eq!(f32b.len(), 12);
    assert_eq!(& f32b[0..4], & 1.0f32.to_le_bytes());
    assert_eq!(& f32b[4..8], & (- 2.5f32).to_le_bytes());
    let f16b = encode_f32_slice(&v, DTypeD::F16).unwrap();
    assert_eq!(f16b.len(), 6);
    assert_eq!(& f16b[0..2], & [0x00, 0x3C]);
    let bf = encode_f32_slice(&v, DTypeD::BF16).unwrap();
    assert_eq!(bf.len(), 6);
    assert_eq!(& bf[0..2], & [0x80, 0x3F]);
    assert!(encode_f32_slice(& [], DTypeD::F16).unwrap().is_empty());
}
