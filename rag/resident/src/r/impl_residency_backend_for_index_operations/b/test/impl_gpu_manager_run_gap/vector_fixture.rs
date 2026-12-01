#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::dim_fixture::DIMFixture;
use std::iter::Iterator;
use std::vec::Vec;

/// `tokens` rows of `DIM` values `seed, seed + 1, ...` as little-endian f32.
pub(crate) fn vectorFixture(tokens: usize, seed: f32) -> Vec<u8> {
    (0..tokens * DIMFixture as usize).flat_map(|i| (seed + i as f32).to_le_bytes()).collect()
}
