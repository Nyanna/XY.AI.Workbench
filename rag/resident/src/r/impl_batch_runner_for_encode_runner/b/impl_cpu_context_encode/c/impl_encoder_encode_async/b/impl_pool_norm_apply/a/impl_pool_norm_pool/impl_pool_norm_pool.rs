use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;
use std::convert::From;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::pool_norm_error::PoolNormError::UnsupportedPooling;
use crate::a::pooling::Pooling::Cls;
use crate::a::pooling::Pooling::Mean;
use crate::a::pooling::Pooling::PerToken;

impl PoolNorm {
    pub(crate) fn pool(
        &self,
        hidden: &[f32],
        mask: &[u8],
        batch: usize,
        seq: usize,
    ) -> Result<Vec<f32>, PoolNormError> {
        self.check_shapes(hidden, mask, batch, seq)?;
        match self.pooling {
            Cls => {
                Err(UnsupportedPooling(format!("{:?}", Pooling::Cls)))
            }
            PerToken => Ok(hidden.to_vec()),
            Mean => {
                let dim = self.dim;
                let mut out = vec![0.0f32; batch * dim];
                let mut acc = vec![0.0f64; dim];
                for b in 0..batch {
                    acc.iter_mut().for_each(|a| *a = 0.0);
                    let mut count = 0usize;
                    for s in 0..seq {
                        let t = b * seq + s;
                        if mask[t] == 0 {
                            continue;
                        }
                        count += 1;
                        let row = &hidden[t * dim..(t + 1) * dim];
                        for (a, v) in acc.iter_mut().zip(row) {
                            *a += f64::from(*v);
                        }
                    }
                    if count > 0 {
                        let n = count as f64;
                        let dst = &mut out[b * dim..(b + 1) * dim];
                        for (d, a) in dst.iter_mut().zip(&acc) {
                            *d = (*a / n) as f32;
                        }
                    }
                }
                Ok(out)
            }
        }
    }
}
