use crate::a::access_method::AccessMethod;
use crate::b::byte_range::ByteRange;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
use std::result::Result::Ok;
use std::vec::Vec;

impl MockIndexIndex {
    pub(crate) fn with_ranges(mut self, ranges: Vec<ByteRange>) -> MockIndexIndex {
        self.methods = vec![AccessMethod::Range];
        self.ranges = Ok(ranges);
        self
    }
}
