use crate::a::d_type_d::DTypeD;
use crate::a::resident_error::ResidentError;
use crate::a::append_f16_row::append_f16_row;
use crate::a::resident_error::ResidentError::Index;
use half::bf16;
use std::iter::Extend;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// Inverse of `encode_vector`.
pub(crate) fn decode_vector(dtype: DTypeD, bytes: &[u8]) -> Result<Vec<f32>, ResidentError> {
    let width = match dtype {
        DTypeD::F32 => 4,
        DTypeD::F16 | DTypeD::BF16 => 2,
        other => {
            return Err(Index(format!("vectors cannot be stored as {other:?}")));
        }
    };
    if bytes.len() % width != 0 {
        return Err(Index(format!(
            "{} vector bytes are not a whole number of {dtype:?} values",
            bytes.len()
        )));
    }
    let mut values = Vec::with_capacity(bytes.len() / width);
    match dtype {
        DTypeD::F16 => append_f16_row(&mut values, bytes),
        DTypeD::BF16 => values.extend(
            bytes.chunks_exact(2).map(|c| bf16::from_le_bytes([c[0], c[1]]).to_f32()),
        ),
        _ => values.extend(
            bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])),
        ),
    }
    Ok(values)
}

#[cfg(test)]
#[path = "test/decode_vector.rs"]
mod tests;
