#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::dim_entry::DIMEntry;
use half::f16;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn f16_vector(seed: f32) -> Vec<u8> {
    (0..DIMEntry).flat_map(|i| f16::from_f32(seed + i as f32 * 0.5).to_le_bytes()).collect()
}
