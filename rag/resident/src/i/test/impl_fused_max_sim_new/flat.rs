use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn flat(m: &[Vec<f32>]) -> Vec<f32> {
    m.iter().flatten().copied().collect()
}
