use crate::b::resident_task_error::ResidentTaskError;
use std::convert::Into;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::b::resident_task_error::ResidentTaskError::Contract;

/// Splits row-major floats into rows of `dim` values.
pub(crate) fn floats_to_rows(
    floats: &[f32],
    dim: usize,
) -> Result<Vec<Vec<f32>>, ResidentTaskError> {
    if dim == 0 {
        return Err(Contract("row dimension is zero".into()));
    }
    if floats.len() % dim != 0 {
        return Err(
            Contract(
                format!("{} floats are not a whole number of rows of {dim}", floats.len()),
            ),
        );
    }
    Ok(floats.chunks_exact(dim).map(<[f32]>::to_vec).collect())
}

#[cfg(test)]
#[path = "test/floats_to_rows.rs"]
mod tests;
