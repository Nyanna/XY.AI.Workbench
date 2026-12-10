#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_decoder::MockDecoder;
use std::option::Option::None;

impl MockDecoder {
    pub(crate) fn new(ids: &[(u64, u64)]) -> Self {
        MockDecoder {
            ids: ids.to_vec(),
            stored_max: None,
            short_vector_id: None,
            fail_rows: false,
        }
    }
}
