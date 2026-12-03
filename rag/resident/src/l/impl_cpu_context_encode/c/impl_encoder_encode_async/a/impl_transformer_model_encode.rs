use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use candle_core::DType as LibDType;
use candle_core::DType;
use candle_core::Tensor;
use std::convert::From;
use std::convert::Into;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
use crate::l::impl_cpu_context_encode::c::impl_encoder_encode_async::a::check_encode_input::check_encode_input;
impl TransformerModel {
    pub(crate) fn encode(
        &self,
        ids: &[u32],
        mask: &[u32],
        rows: usize,
        seq_len: usize,
    ) -> Result<Vec<f32>, TransformerError> {
        let cells = check_encode_input(self, ids, mask, rows, seq_len)?;
        let total = cells * self.hidden;
        if cells == 0 {
            return Ok(Vec::new());
        }
        let forward = || -> candle_core::Result<Vec<f32>> {
            let shape = (rows, seq_len);
            let input_ids = Tensor::from_vec(ids.to_vec(), shape, &self.device)?;
            let token_types = input_ids.zeros_like()?;
            let valid: Vec<u32> = mask.iter().map(|&m| u32::from(m != 0)).collect();
            let attention = Tensor::from_vec(valid, shape, &self.device)?;
            let hidden = self.model.forward(&input_ids, &token_types, Some(&attention))?;
            hidden.to_dtype(LibDType::F32)?.flatten_all()?.to_vec1::<f32>()
        };
        let out = forward().map_err(|e| encoding_failed(e.to_string()))?;
        if out.len() != total {
            return Err(
                encoding_failed(format!("Ausgabelänge {} statt {total}", out.len())),
            );
        }
        if out.iter().any(|v| !v.is_finite()) {
            return Err(encoding_failed("Ausgabe enthält nicht-endliche Werte"));
        }
        Ok(out)
    }
}
pub(crate) fn encoding_failed(reason: impl Into<String>) -> TransformerError {
    TransformerError::EncodingFailed {
        reason: reason.into(),
    }
}
