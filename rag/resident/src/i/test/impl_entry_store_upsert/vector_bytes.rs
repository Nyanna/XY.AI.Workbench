#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::dim_index::DIMIndex;
use half::f16;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn vector_bytes(seed: u64) -> Vec<u8> {
    (0..DIMIndex)
        .flat_map(|i| f16::from_f32(seed as f32 + i as f32 * 0.5).to_le_bytes())
        .collect()
}
