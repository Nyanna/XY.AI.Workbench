use crate::a::d_type_d::DTypeD;
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::decode_rows::decode_rows;
use half::bf16;
use half::f16;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn rows_are_decoded_for_every_supported_dtype() {
    let values = [1.5f32, -2.0, 0.25];
    let f32_bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    let f16_bytes: Vec<u8> = values
        .iter()
        .flat_map(|v| f16::from_f32(*v).to_le_bytes())
        .collect();
    let bf16_bytes: Vec<u8> = values
        .iter()
        .flat_map(|v| bf16::from_f32(*v).to_le_bytes())
        .collect();
    assert_eq!(decode_rows(DTypeD::F32, & f32_bytes), values);
    assert_eq!(decode_rows(DTypeD::F16, & f16_bytes), values);
    assert_eq!(decode_rows(DTypeD::BF16, & bf16_bytes), values);
}
