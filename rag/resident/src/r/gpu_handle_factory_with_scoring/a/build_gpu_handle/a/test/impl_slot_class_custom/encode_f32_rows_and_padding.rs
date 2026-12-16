use crate::a::d_type_d::DTypeD;
use crate::a::mask_value::MASK_VALUE;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::a::encode_slot::encode_slot;
use std::convert::TryInto;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn encode_f32_rows_and_padding() {
    let class = SlotClass::custom(3).unwrap();
    let bytes = encode_slot(class, 2, DTypeD::F32, 2, &[1.0, 2.0, 3.0, 4.0]).unwrap();
    assert_eq!(bytes.len(), 3 * 2 * 4);
    let words: Vec<f32> = bytes
        .chunks(4)
        .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
        .collect();
    assert_eq!(words, vec![1.0, 2.0, 3.0, 4.0, MASK_VALUE, MASK_VALUE]);
}
