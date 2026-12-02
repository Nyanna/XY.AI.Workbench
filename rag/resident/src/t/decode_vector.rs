use crate::a::d_type::DType;
use crate::l::impl_cpu_context_score::impl_cpu_context_score::append_f16_row;
use crate::t::resident_error::ResidentError;
use half::bf16;
use std::result::Result;
use std::vec::Vec;

/// Inverse of `encode_vector`.
pub(crate) fn decode_vector(dtype: DType, bytes: &[u8]) -> Result<Vec<f32>, ResidentError> {
    let width = match dtype {
        DType::F32 => 4,
        DType::F16 | DType::BF16 => 2,
        other => {
            return Err(ResidentError::Index(format!("vectors cannot be stored as {other:?}")));
        }
    };
    if bytes.len() % width != 0 {
        return Err(ResidentError::Index(format!(
            "{} vector bytes are not a whole number of {dtype:?} values",
            bytes.len()
        )));
    }
    let mut values = Vec::with_capacity(bytes.len() / width);
    match dtype {
        DType::F16 => append_f16_row(&mut values, bytes),
        DType::BF16 => values.extend(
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
