use crate::a::lib_tensor::LibTensor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::l::impl_cpu_context_encode::c::impl_encoder_encode_async::a::check_encode_input::check_encode_input;
use crate::l::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::encoding_failed;
use candle_core::DType;
use candle_core::Tensor;
use std::convert::From;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

impl TransformerModel {
    /// Forward pass whose hidden states stay on the model's device: `[rows, seq_len, hidden]`,
    /// F32. The work is enqueued on the device's stream; nothing waits for it.
    pub(crate) fn forward_hidden(
        &self,
        ids: &[u32],
        mask: &[u32],
        rows: usize,
        seq_len: usize,
    ) -> Result<LibTensor, TransformerError> {
        if check_encode_input(self, ids, mask, rows, seq_len)? == 0 {
            return Err(encoding_failed("empty batch"));
        }
        let forward = || -> candle_core::Result<Tensor> {
            let shape = (rows, seq_len);
            let input_ids = Tensor::from_vec(ids.to_vec(), shape, &self.device)?;
            let token_types = input_ids.zeros_like()?;
            let valid: Vec<u32> = mask.iter().map(|&m| u32::from(m != 0)).collect();
            let attention = Tensor::from_vec(valid, shape, &self.device)?;
            self.model.forward(&input_ids, &token_types, Some(&attention))?.to_dtype(DType::F32)
        };
        let tensor = forward().map_err(|e| encoding_failed(e.to_string()))?;
        Ok(LibTensor { tensor, borrowed: false })
    }
}

#[cfg(test)]
#[path = "test/impl_transformer_model_forward_hidden.rs"]
mod tests;
