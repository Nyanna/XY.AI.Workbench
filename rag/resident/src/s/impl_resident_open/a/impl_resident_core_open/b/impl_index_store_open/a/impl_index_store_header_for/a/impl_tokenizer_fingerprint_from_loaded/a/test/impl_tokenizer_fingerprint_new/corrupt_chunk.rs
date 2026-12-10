#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::chunk::chunk;
use std::ops::IndexMut;

pub(crate) fn corrupt_chunk(bytes: &mut [u8], group: usize, root: usize) {
    let range = chunk(bytes, group, root);
    bytes[range].fill(0xAB);
}
