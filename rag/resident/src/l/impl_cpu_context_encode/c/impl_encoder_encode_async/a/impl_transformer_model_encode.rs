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

impl TransformerModel {
    pub(crate) fn encode(
        &self,
        ids: &[u32],
        mask: &[u32],
        rows: usize,
        seq_len: usize,
    ) -> Result<Vec<f32>, TransformerError> {
        let cells = rows
            .checked_mul(seq_len)
            .ok_or_else(|| encoding_failed(format!("Überlauf: {rows} * {seq_len}")))?;
        if ids.len() != cells {
            return Err(
                encoding_failed(
                    format!(
                        "ids hat {} Werte, erwartet {rows} * {seq_len} = {cells}", ids
                        .len()
                    ),
                ),
            );
        }
        if mask.len() != cells {
            return Err(
                encoding_failed(
                    format!(
                        "mask hat {} Werte, erwartet {rows} * {seq_len} = {cells}", mask
                        .len()
                    ),
                ),
            );
        }
        if seq_len > self.max_seq_len {
            return Err(
                encoding_failed(
                    format!(
                        "seq_len {seq_len} überschreitet max_seq_len {}", self
                        .max_seq_len
                    ),
                ),
            );
        }
        let vocab = self.config.vocab_size as u64;
        if let Some(bad) = ids.iter().find(|&&id| u64::from(id) >= vocab) {
            return Err(
                encoding_failed(
                    format!("Token-ID {bad} liegt außerhalb von vocab_size {vocab}"),
                ),
            );
        }
        let total = cells
            .checked_mul(self.hidden)
            .ok_or_else(|| encoding_failed(
                format!("Überlauf: {cells} * {}", self.hidden),
            ))?;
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
