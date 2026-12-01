use std::iter::Iterator;
use std::ops::Sub;

pub(crate) fn closeBatch(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len()
        && a
            .iter()
            .zip(b)
            .all(|(x, y)| (x - y).abs() <= 1e-4 * x.abs().max(y.abs()).max(1e-2))
}
