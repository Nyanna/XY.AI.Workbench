use crate::a::norm_epsilon::NORM_EPSILON;
use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use std::cmp::PartialEq;
use std::convert::From;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::normalization::Normalization::None;
use crate::a::pool_norm_error::PoolNormError::ShapeMismatch;
use crate::a::pool_norm_error::PoolNormError::ZeroDimension;

impl PoolNorm {
    pub(crate) fn normalize(&self, vectors: &mut [f32]) -> Result<usize, PoolNormError> {
        if self.dim == 0 {
            return Err(ZeroDimension);
        }
        if vectors.len() % self.dim != 0 {
            return Err(
                ShapeMismatch(
                    format!(
                        "vectors length {} is not a multiple of dim {}", vectors.len(),
                        self.dim
                    ),
                ),
            );
        }
        if self.normalization == None {
            return Ok(0);
        }
        let eps = f64::from(NORM_EPSILON);
        let mut degenerate = 0usize;
        for v in vectors.chunks_exact_mut(self.dim) {
            let sum: f64 = v.iter().map(|x| f64::from(*x) * f64::from(*x)).sum();
            let n = sum.sqrt();
            if n.is_nan() {
                continue;
            }
            if n < eps {
                degenerate += 1;
            }
            let n_c = n.max(eps);
            for x in v.iter_mut() {
                *x = (f64::from(*x) / n_c) as f32;
            }
        }
        Ok(degenerate)
    }
}
