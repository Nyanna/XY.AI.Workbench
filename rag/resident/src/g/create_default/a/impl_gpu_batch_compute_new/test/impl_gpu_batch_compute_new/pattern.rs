use crate::a::compute_error::ComputeError;
use crate::a::float_batch::FloatBatch;
use std::iter::Iterator;

pub(crate) fn pattern(rows: usize, cols: usize, seed: f32) -> FloatBatch {
    let data = (0..rows * cols)
        .map(|i| ((i as f32 * 0.37 + seed).sin()) * 3.0)
        .collect();
    FloatBatch::new(rows, cols, data).unwrap()
}
