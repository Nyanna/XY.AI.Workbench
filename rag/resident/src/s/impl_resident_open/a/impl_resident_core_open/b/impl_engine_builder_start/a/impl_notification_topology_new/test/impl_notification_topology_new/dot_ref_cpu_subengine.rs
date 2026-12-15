use std::iter::Iterator;

pub(crate) fn dot_refCpuSubengine(q: &[f32], x: &[f32]) -> f64 {
    q.iter().zip(x).map(|(a, b)| *a as f64 * *b as f64).sum()
}
