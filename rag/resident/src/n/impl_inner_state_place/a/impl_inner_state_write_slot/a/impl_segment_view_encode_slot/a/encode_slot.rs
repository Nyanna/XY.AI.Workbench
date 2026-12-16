use crate::c::slot_error::SlotError::TooManyTokens;
use crate::c::slot_error::SlotError::UnsupportedDType;
use crate::c::slot_error::SlotError::ValueCountMismatch;
use crate::a::d_type_d::DTypeD;
use crate::a::mask_value::MASK_VALUE;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::f32_to_bf16_bits_float::f32_to_bf16_bitsFloat;
use crate::a::f32_to_f16_bits_float::f32_to_f16_bitsFloat;
use crate::d::slot_size::slot_size;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// Encodes a full slot: token rows in input order, then mask-valued padding rows.
pub(crate) fn encode_slot(
    class: SlotClass,
    dim: u32,
    dtype: DTypeD,
    tokens: usize,
    values: &[f32],
) -> Result<Vec<u8>, SlotError> {
    let size = slot_size(class, dim, dtype)?;
    if !matches!(dtype, DTypeD::F32 | DTypeD::F16 | DTypeD::BF16) {
        return Err(UnsupportedDType {
            dtype,
        });
    }
    let max = class.max_tokens() as usize;
    if tokens > max {
        return Err(TooManyTokens {
            tokens,
            max,
        });
    }
    let dim = dim as usize;
    let expected = tokens * dim;
    if values.len() != expected {
        return Err(ValueCountMismatch {
            expected,
            got: values.len(),
        });
    }
    let mut out = Vec::with_capacity(size as usize);
    for &v in values {
        push_element(&mut out, dtype, v);
    }
    for _ in 0..(max - tokens) * dim {
        push_element(&mut out, dtype, MASK_VALUE);
    }
    debug_assert_eq!(out.len(), size as usize);
    Ok(out)
}

pub(crate) fn push_element(out: &mut Vec<u8>, dtype: DTypeD, value: f32) {
    match dtype {
        DTypeD::F32 => out.extend_from_slice(&value.to_le_bytes()),
        DTypeD::F16 => out.extend_from_slice(&f32_to_f16_bitsFloat(value).to_le_bytes()),
        DTypeD::BF16 => out.extend_from_slice(&f32_to_bf16_bitsFloat(value).to_le_bytes()),
        _ => unreachable!("dtype validated by caller"),
    }
}
