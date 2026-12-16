use crate::a::resident_error::ResidentError::Index;
use crate::a::d_type_d::DTypeD;
use crate::a::resident_error::ResidentError;
use half::bf16;
use half::f16;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// Little-endian storage bytes of `values` in `dtype`; only float dtypes hold vectors.
pub(crate) fn encode_vector(dtype: DTypeD, values: &[f32]) -> Result<Vec<u8>, ResidentError> {
    match dtype {
        DTypeD::F32 => Ok(values.iter().flat_map(|v| v.to_le_bytes()).collect()),
        DTypeD::F16 => Ok(values.iter().flat_map(|v| f16::from_f32(*v).to_le_bytes()).collect()),
        DTypeD::BF16 => Ok(values.iter().flat_map(|v| bf16::from_f32(*v).to_le_bytes()).collect()),
        other => Err(Index(format!("vectors cannot be stored as {other:?}"))),
    }
}

#[cfg(test)]
#[path = "test/encode_vector.rs"]
mod tests;
