use crate::a::compute_error::ComputeError;
use crate::a::float_batch::FloatBatch;

pub(crate) fn fb(rows: usize, cols: usize, data: &[f32]) -> FloatBatch {
    FloatBatch::new(rows, cols, data.to_vec()).unwrap()
}
