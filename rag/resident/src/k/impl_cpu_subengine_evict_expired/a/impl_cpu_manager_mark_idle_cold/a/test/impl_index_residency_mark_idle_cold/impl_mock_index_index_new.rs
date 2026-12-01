use crate::a::access_method::AccessMethod;
use crate::b::byte_range::ByteRange;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Err;
use std::sync::Mutex;
use std::vec::Vec;

impl MockIndexIndex {
    pub(crate) fn new(ids: &[u64]) -> MockIndexIndex {
        MockIndexIndex {
            entries: ids
                .iter()
                .map(|&i| (i, (vec![i as u8; 4], vec![i as u8 + 100])))
                .collect(),
            methods: Vec::new(),
            ranges: Err(IndexError::Unsupported(AccessMethod::Range)),
            panic_on: None,
            reads: Mutex::new(Vec::new()),
            range_calls: Mutex::new(Vec::new()),
            signal: StampSignal::new(Stamp(0)),
        }
    }
}
