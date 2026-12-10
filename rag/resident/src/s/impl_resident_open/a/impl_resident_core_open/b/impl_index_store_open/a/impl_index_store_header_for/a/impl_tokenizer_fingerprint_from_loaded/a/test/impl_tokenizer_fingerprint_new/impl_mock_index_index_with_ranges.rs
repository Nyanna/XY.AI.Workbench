use crate::a::access_method::AccessMethod;
use crate::b::byte_range::ByteRange;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
use std::result::Result::Ok;
use std::vec::Vec;

impl MockIndexIndex {
    pub(crate) fn with_ranges(mut self, ranges: Vec<ByteRange>) -> MockIndexIndex {
        self.methods = vec![AccessMethod::Range];
        self.ranges = Ok(ranges);
        self
    }
}
