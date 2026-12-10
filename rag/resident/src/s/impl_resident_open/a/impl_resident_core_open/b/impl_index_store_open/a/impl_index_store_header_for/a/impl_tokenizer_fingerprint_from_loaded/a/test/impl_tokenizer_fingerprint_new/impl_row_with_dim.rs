#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use half::f16;
use std::iter::Iterator;
use std::option::Option::None;

impl Row {
    pub(crate) fn with_dim(id: u64, stamp: u64, dim: usize) -> Row {
        Row {
            id,
            stamp,
            vector: (0..dim as u64)
                .map(|i| f16::from_f32((id * 7 + i) as f32 * 0.25).to_bits())
                .collect(),
            file: format!("dir/file{id}.txt"),
            start: id * 10,
            end: id * 10 + 5,
            checksum: None,
        }
    }
}
