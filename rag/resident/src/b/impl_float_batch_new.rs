use crate::a::compute_error::ComputeError;
use crate::a::float_batch::FloatBatch;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::compute_error::ComputeError::Mismatch;
use crate::a::compute_error::ComputeError::Overflow;

impl FloatBatch {
    pub(crate) fn new(rows: usize, cols: usize, data: Vec<f32>) -> Result<Self, ComputeError> {
        let len = rows.checked_mul(cols).ok_or(Overflow)?;
        if data.len() != len {
            return Err(
                Mismatch(
                    format!(
                        "batch [{rows}, {cols}] needs {len} values, got {}", data.len()
                    ),
                ),
            );
        }
        Ok(Self { rows, cols, data })
    }
}

#[cfg(test)]
#[path = "test/impl_float_batch_new.rs"]
mod tests;
