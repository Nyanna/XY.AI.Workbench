use crate::a::lib_tensor::LibTensor;
use crate::a::norm_epsilon::NORM_EPSILON;
use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pooling::Pooling::Mean;
use candle_core::Result as CandleResult;
use candle_core::Tensor;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Fn;
use std::ops::Index;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

/// Mean pooling over the unmasked tokens of `hidden` (`[rows, seq_len, dim]`, F32) and, if the
/// model asks for it, L2 normalization, both on the tensor's device. Rows without a token stay
/// zero, like on the CPU.
pub(crate) fn pool_on_device(
    hidden: &LibTensor,
    mask: &[u32],
    pool_norm: &PoolNorm,
) -> Result<LibTensor, String> {
    if pool_norm.pooling != Mean {
        return Err(format!("pooling {:?} is not supported on the device", pool_norm.pooling));
    }
    let dims = hidden.tensor.dims().to_vec();
    if dims.len() != 3 || dims[2] != pool_norm.dim || mask.len() != dims[0] * dims[1] {
        return Err(format!(
            "hidden states {dims:?} with {} mask values do not fit dimension {}",
            mask.len(),
            pool_norm.dim
        ));
    }
    let pool = || -> CandleResult<Tensor> {
        let weights: Vec<f32> = mask.iter().map(|&m| if m != 0 { 1.0 } else { 0.0 }).collect();
        let weights = Tensor::from_vec(weights, (dims[0], dims[1]), hidden.tensor.device())?;
        let summed = hidden.tensor.broadcast_mul(&weights.unsqueeze(2)?)?.sum(1)?;
        let mean = summed.broadcast_div(&weights.sum_keepdim(1)?.maximum(1f32)?)?;
        if pool_norm.normalization != Normalization::L2 {
            return Ok(mean);
        }
        let norms = mean.sqr()?.sum_keepdim(1)?.sqrt()?.maximum(NORM_EPSILON)?;
        mean.broadcast_div(&norms)
    };
    let tensor = pool().map_err(|e| e.to_string())?;
    Ok(LibTensor { tensor, borrowed: false })
}

#[cfg(test)]
#[path = "test/pool_on_device.rs"]
mod tests;
