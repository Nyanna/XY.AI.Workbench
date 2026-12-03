use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::l::impl_cpu_context_encode::c::impl_encoder_encode_async::a::impl_transformer_model_encode::encoding_failed;
use std::convert::From;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

/// Validates a padded encoder batch; returns its cell count `rows * seq_len`.
pub(crate) fn check_encode_input(
    model: &TransformerModel,
    ids: &[u32],
    mask: &[u32],
    rows: usize,
    seq_len: usize,
) -> Result<usize, TransformerError> {
    let cells = rows
        .checked_mul(seq_len)
        .ok_or_else(|| encoding_failed(format!("Überlauf: {rows} * {seq_len}")))?;
    if ids.len() != cells {
        return Err(encoding_failed(format!(
            "ids hat {} Werte, erwartet {rows} * {seq_len} = {cells}",
            ids.len()
        )));
    }
    if mask.len() != cells {
        return Err(encoding_failed(format!(
            "mask hat {} Werte, erwartet {rows} * {seq_len} = {cells}",
            mask.len()
        )));
    }
    if seq_len > model.max_seq_len {
        return Err(encoding_failed(format!(
            "seq_len {seq_len} überschreitet max_seq_len {}",
            model.max_seq_len
        )));
    }
    let vocab = model.config.vocab_size as u64;
    if let Some(bad) = ids.iter().find(|&&id| u64::from(id) >= vocab) {
        return Err(encoding_failed(format!(
            "Token-ID {bad} liegt außerhalb von vocab_size {vocab}"
        )));
    }
    cells
        .checked_mul(model.hidden)
        .ok_or_else(|| encoding_failed(format!("Überlauf: {cells} * {}", model.hidden)))?;
    Ok(cells)
}
