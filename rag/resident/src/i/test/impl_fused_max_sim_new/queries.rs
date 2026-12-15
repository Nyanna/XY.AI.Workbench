use crate::i::impl_fused_max_sim_new::tests::dim_max::DIMMax;
use crate::i::impl_fused_max_sim_new::tests::val::val;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn queries() -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let q0: Vec<f32> = (0..2 * DIMMax).map(|i| val(i + 101)).collect();
    let q1: Vec<f32> = (0..DIMMax).map(|i| val(i + 202)).collect();
    (q0, q1, Vec::new())
}
