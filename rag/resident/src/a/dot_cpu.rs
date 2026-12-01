use std::iter::Iterator;
use std::ops::Mul;

/// Panics if `a.len() != b.len()`.
pub(crate) fn dotCpu(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "dot: length mismatch");
    let mut lanes = [0.0f32; 8];
    let ca = a.chunks_exact(8);
    let cb = b.chunks_exact(8);
    let ra = ca.remainder();
    let rb = cb.remainder();
    for (x, y) in ca.zip(cb) {
        for j in 0..8 {
            lanes[j] += x[j] * y[j];
        }
    }
    let mut rest = 0.0f32;
    for (x, y) in ra.iter().zip(rb) {
        rest += x * y;
    }
    let l = lanes;
    (((l[0] + l[1]) + (l[2] + l[3])) + ((l[4] + l[5]) + (l[6] + l[7]))) + rest
}

#[cfg(test)]
#[path = "test/dot_cpu.rs"]
mod tests;
