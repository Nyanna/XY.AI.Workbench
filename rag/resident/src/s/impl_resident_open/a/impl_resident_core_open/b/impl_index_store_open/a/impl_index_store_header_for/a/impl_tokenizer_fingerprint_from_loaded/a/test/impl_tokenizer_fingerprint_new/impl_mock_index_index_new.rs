use crate::a::access_method::AccessMethod;
use crate::b::byte_range::ByteRange;
use crate::b::index_error::IndexError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Err;
use std::sync::Mutex;
use std::vec::Vec;
use crate::a::access_method::AccessMethod::Range;
use crate::b::index_error::IndexError::Unsupported;

impl MockIndexIndex {
    pub(crate) fn new(ids: &[u64]) -> MockIndexIndex {
        MockIndexIndex {
            entries: ids
                .iter()
                .map(|&i| (i, (vec![i as u8; 4], vec![i as u8 + 100])))
                .collect(),
            methods: Vec::new(),
            ranges: Err(Unsupported(Range)),
            panic_on: None,
            reads: Mutex::new(Vec::new()),
            range_calls: Mutex::new(Vec::new()),
            signal: StampSignal::new(Stamp(0)),
        }
    }
}
