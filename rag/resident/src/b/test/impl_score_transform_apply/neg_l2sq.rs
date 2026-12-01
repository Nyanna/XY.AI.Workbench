use std::iter::Iterator;
use std::ops::Sub;

pub(crate) fn neg_l2sq(a: &[f32], b: &[f32]) -> f32 {
    -a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f32>()
}
