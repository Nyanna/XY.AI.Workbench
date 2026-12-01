use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn sorted_valid(samples: &[f64]) -> Vec<f64> {
    let mut v: Vec<f64> = samples.iter().copied().filter(|x| x.is_finite()).collect();
    v.sort_by(|a, b| a.total_cmp(b));
    v
}
