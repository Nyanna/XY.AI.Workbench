use crate::b::no_valid_token_score::NO_VALID_TOKEN_SCORE;
use std::convert::From;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

pub(crate) fn fused_reference(
        queries: &[f32],
        docs: &[Vec<f32>],
        effective: &[usize],
        order: &[u32],
        query_len: usize,
        dim: usize,
    ) -> Vec<f64> {
        order
            .iter()
            .map(|slot| {
                let doc = &docs[*slot as usize];
                let len = effective[*slot as usize];
                (0..query_len)
                    .map(|t| {
                        if len == 0 {
                            return f64::from(NO_VALID_TOKEN_SCORE);
                        }
                        (0..len)
                            .map(|d| {
                                (0..dim)
                                    .map(|i| {
                                        f64::from(queries[t * dim + i])
                                            * f64::from(doc[d * dim + i])
                                    })
                                    .sum::<f64>()
                            })
                            .fold(f64::NEG_INFINITY, f64::max)
                    })
                    .sum()
            })
            .collect()
    }
