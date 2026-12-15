use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::pool_norm_error::PoolNormError::ShapeMismatch;
use crate::a::pool_norm_error::PoolNormError::ZeroDimension;

impl PoolNorm {
    pub(crate) fn check_shapes(
        &self,
        hidden: &[f32],
        mask: &[u8],
        batch: usize,
        seq: usize,
    ) -> Result<(), PoolNormError> {
        if self.dim == 0 {
            return Err(ZeroDimension);
        }
        let tokens = batch
            .checked_mul(seq)
            .ok_or_else(|| {
                ShapeMismatch(
                    format!("batch {batch} * seq {seq} overflows"),
                )
            })?;
        let expected = tokens
            .checked_mul(self.dim)
            .ok_or_else(|| {
                ShapeMismatch(
                    format!("batch*seq {tokens} * dim {} overflows", self.dim),
                )
            })?;
        if hidden.len() != expected {
            return Err(
                ShapeMismatch(
                    format!(
                        "hidden length {} != batch*seq*dim {}", hidden.len(), expected
                    ),
                ),
            );
        }
        if mask.len() != tokens {
            return Err(
                ShapeMismatch(
                    format!("mask length {} != batch*seq {}", mask.len(), tokens),
                ),
            );
        }
        Ok(())
    }
}
