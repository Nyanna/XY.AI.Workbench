#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_decoder::MockDecoder;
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
