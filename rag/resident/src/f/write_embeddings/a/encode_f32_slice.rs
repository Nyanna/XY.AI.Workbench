use crate::a::d_type_d::DTypeD;
use crate::d::output_error::OutputError;
use crate::a::f32_to_bf16_bits_float::f32_to_bf16_bitsFloat;
use crate::a::f32_to_f16_bits_float::f32_to_f16_bitsFloat;
use crate::b::is_supported_output::is_supported_output;
use crate::d::output_error::OutputError::Incompatible;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// Little-endian bytes of `vectors` in `dtype`.
pub(crate) fn encode_f32_slice(vectors: &[f32], dtype: DTypeD) -> Result<Vec<u8>, OutputError> {
    if !is_supported_output(dtype) {
        return Err(Incompatible(dtype));
    }
    let mut out = Vec::with_capacity(vectors.len() * dtype.size_in_bytes());
    match dtype {
        DTypeD::F32 => {
            for v in vectors {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        DTypeD::F16 => {
            for v in vectors {
                out.extend_from_slice(&f32_to_f16_bitsFloat(*v).to_le_bytes());
            }
        }
        _ => {
            for v in vectors {
                out.extend_from_slice(&f32_to_bf16_bitsFloat(*v).to_le_bytes());
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "test/encode_f32_slice.rs"]
mod tests;
