use std::iter::Iterator;
use std::ops::Mul;

/// Scales every `dim`-wide row of `values` to unit length; zero rows stay zero.
pub(crate) fn l2_normalize_rows(values: &mut [f32], dim: usize) {
    if dim == 0 {
        return;
    }
    for row in values.chunks_exact_mut(dim) {
        let norm = row.iter().map(|v| v * v).sum::<f32>().sqrt();
        if norm > 0.0 {
            row.iter_mut().for_each(|v| *v /= norm);
        }
    }
}
