#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::dim_entry::DIMEntry;
use half::f16;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn f16_vector(seed: f32) -> Vec<u8> {
    (0..DIMEntry).flat_map(|i| f16::from_f32(seed + i as f32 * 0.5).to_le_bytes()).collect()
}
