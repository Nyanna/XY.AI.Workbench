use std::iter::Iterator;

pub(crate) fn negl2_refCpuSubengine(q: &[f32], x: &[f32]) -> f64 {
    -q.iter().zip(x).map(|(a, b)| (*a as f64 - *b as f64).powi(2)).sum::<f64>()
}
