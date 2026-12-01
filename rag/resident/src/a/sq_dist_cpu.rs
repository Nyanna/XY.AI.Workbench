use std::iter::Iterator;
use std::ops::Sub;

/// Squared Euclidean distance; panics if `a.len() != b.len()`.
pub(crate) fn sq_distCpu(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "sq_dist: length mismatch");
    let mut lanes = [0.0f32; 8];
    let ca = a.chunks_exact(8);
    let cb = b.chunks_exact(8);
    let ra = ca.remainder();
    let rb = cb.remainder();
    for (x, y) in ca.zip(cb) {
        for j in 0..8 {
            let d = x[j] - y[j];
            lanes[j] += d * d;
        }
    }
    let mut rest = 0.0f32;
    for (x, y) in ra.iter().zip(rb) {
        let d = x - y;
        rest += d * d;
    }
    let l = lanes;
    (((l[0] + l[1]) + (l[2] + l[3])) + ((l[4] + l[5]) + (l[6] + l[7]))) + rest
}

#[cfg(test)]
#[path = "test/sq_dist_cpu.rs"]
mod tests;
