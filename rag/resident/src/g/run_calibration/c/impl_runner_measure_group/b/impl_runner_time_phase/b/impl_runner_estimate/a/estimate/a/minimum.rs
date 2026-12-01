use std::iter::Iterator;
use std::option::Option;

pub(crate) fn minimum(samples: &[f64]) -> Option<f64> {
    samples
        .iter()
        .copied()
        .filter(|x| x.is_finite())
        .min_by(|a, b| a.total_cmp(b))
}
