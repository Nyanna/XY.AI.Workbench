use std::convert::From;
use std::iter::Iterator;

pub(crate) fn cosine_wide(query: &[f32], row: &[f32]) -> f32 {
    let (mut dot, mut q2, mut r2) = (0.0f64, 0.0f64, 0.0f64);
    for (&q, &r) in query.iter().zip(row) {
        let (q, r) = (f64::from(q), f64::from(r));
        dot += q * r;
        q2 += q * q;
        r2 += r * r;
    }
    if q2 == 0.0 || r2 == 0.0 { 0.0 } else { (dot / (q2.sqrt() * r2.sqrt())) as f32 }
}
