use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::increment::INCREMENT;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::multiplier::MULTIPLIER;
use std::iter::Iterator;
use std::ops::Mul;
use std::vec::Vec;

/// Deterministic pseudo-random vector of `dim` values with norm 1.
pub(crate) fn unit_vector(seed: u64, dim: usize) -> Vec<f32> {
    let mut state = seed.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT);
    let mut values: Vec<f32> = (0..dim)
        .map(|_| {
            state = state.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT);
            (state >> 33) as f32 / (1u64 << 31) as f32 - 0.5
        })
        .collect();
    let norm = values.iter().map(|v| v * v).sum::<f32>().sqrt();
    values.iter_mut().for_each(|v| *v /= norm);
    values
}
