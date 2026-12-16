use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::b::resident_task_error::ResidentTaskError;
use std::convert::Into;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// Joins rows of equal, non-zero length into row-major floats; returns them with the row length.
/// No rows yield no floats and dimension 0.
pub(crate) fn rows_to_floats(rows: &[Vec<f32>]) -> Result<(Vec<f32>, usize), ResidentTaskError> {
    let Some(first) = rows.first() else {
        return Ok((Vec::new(), 0));
    };
    let dim = first.len();
    if dim == 0 {
        return Err(Contract("row dimension is zero".into()));
    }
    if let Some(row) = rows.iter().position(|r| r.len() != dim) {
        return Err(
            Contract(
                format!("row {row} has {} values, expected {dim}", rows[row].len()),
            ),
        );
    }
    let mut floats = Vec::with_capacity(rows.len() * dim);
    for row in rows {
        floats.extend_from_slice(row);
    }
    Ok((floats, dim))
}

#[cfg(test)]
#[path = "test/rows_to_floats.rs"]
mod tests;
