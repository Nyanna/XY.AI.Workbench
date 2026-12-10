use crate::a::d_type::DType;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::to_storage_bytes::a::f32_to_bf16_bits_encoder_interface::f32_to_bf16_bitsEncoderInterface;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::to_storage_bytes::a::f32_to_f16_bits_encoder_interface::f32_to_f16_bitsEncoderInterface;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

pub(crate) fn to_storage_bytes(values: &[f32], dtype: DType) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(values.len() * dtype.size_in_bytes());
    match dtype {
        DType::F32 => values.iter().for_each(|v| out.extend_from_slice(&v.to_le_bytes())),
        DType::F16 => {
            values
                .iter()
                .for_each(|&v| out.extend_from_slice(&f32_to_f16_bitsEncoderInterface(v).to_le_bytes()))
        }
        DType::BF16 => {
            values
                .iter()
                .for_each(|&v| out.extend_from_slice(&f32_to_bf16_bitsEncoderInterface(v).to_le_bytes()))
        }
        other => {
            return Err(format!("unsupported storage type {}", other.to_safetensors()));
        }
    }
    Ok(out)
}
