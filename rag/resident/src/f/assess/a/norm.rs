use std::convert::From;
use std::iter::Iterator;

pub(crate) fn norm(v: &[f32]) -> f64 {
    v.iter().map(|x| f64::from(*x) * f64::from(*x)).sum::<f64>().sqrt()
}
