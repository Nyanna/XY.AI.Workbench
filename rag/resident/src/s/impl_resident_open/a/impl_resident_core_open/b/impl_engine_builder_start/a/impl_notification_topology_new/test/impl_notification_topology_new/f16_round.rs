use half::f16;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn f16_round(values: &[f32]) -> Vec<f32> {
    values.iter().map(|v| f16::from_f32(*v).to_f32()).collect()
}
