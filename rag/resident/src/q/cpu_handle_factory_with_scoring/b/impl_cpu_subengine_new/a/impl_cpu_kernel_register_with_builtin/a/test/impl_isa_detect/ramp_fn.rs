use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn ramp(n: usize, seed: f32) -> Vec<f32> {
    (0..n).map(|i| ((i as f32 * 0.37 + seed).sin()) * 2.0).collect()
}
