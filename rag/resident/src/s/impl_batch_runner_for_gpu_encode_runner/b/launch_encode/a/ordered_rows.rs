use crate::a::lib_tensor::LibTensor;
use candle_core::Result as CandleResult;
use candle_core::Tensor;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

/// The pooled rows of all token batches in row order, as one contiguous `[total, dim]` tensor on
/// their device; `groups` holds each token batch's row positions and pooled rows.
pub(crate) fn ordered_rows(groups: &[(Vec<u32>, LibTensor)], total: usize) -> Result<LibTensor, String> {
    let Some((_, first)) = groups.first() else {
        return Err("no pooled rows".to_string());
    };
    let mut source = vec![u32::MAX; total];
    let mut offset = 0usize;
    for (positions, rows) in groups {
        let count = rows.tensor.dims().first().copied().unwrap_or(0);
        if count != positions.len() {
            return Err(format!("{count} pooled rows for {} positions", positions.len()));
        }
        for (i, position) in positions.iter().enumerate() {
            let Some(slot) = source.get_mut(*position as usize) else {
                return Err(format!("row position {position} is outside of {total} rows"));
            };
            *slot = (offset + i) as u32;
        }
        offset += count;
    }
    if let Some(row) = source.iter().position(|s| *s == u32::MAX) {
        return Err(format!("row {row} was not pooled"));
    }
    let order = || -> CandleResult<Tensor> {
        let parts: Vec<&Tensor> = groups.iter().map(|(_, rows)| &rows.tensor).collect();
        let all = Tensor::cat(&parts, 0)?;
        let index = Tensor::from_vec(source.clone(), total, first.tensor.device())?;
        all.index_select(&index, 0)?.contiguous()
    };
    let tensor = order().map_err(|e| e.to_string())?;
    Ok(LibTensor { tensor, borrowed: false })
}

#[cfg(test)]
#[path = "test/ordered_rows.rs"]
mod tests;
