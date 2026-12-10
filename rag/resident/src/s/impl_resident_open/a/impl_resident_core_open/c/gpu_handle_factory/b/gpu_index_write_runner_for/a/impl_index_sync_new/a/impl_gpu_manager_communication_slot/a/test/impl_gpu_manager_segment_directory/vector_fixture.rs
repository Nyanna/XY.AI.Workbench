#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::dim_fixture::DIMFixture;
use std::iter::Iterator;
use std::vec::Vec;

/// `tokens` rows of `DIM` values `seed, seed + 1, ...` as little-endian f32.
pub(crate) fn vectorFixture(tokens: usize, seed: f32) -> Vec<u8> {
    (0..tokens * DIMFixture as usize).flat_map(|i| (seed + i as f32).to_le_bytes()).collect()
}
