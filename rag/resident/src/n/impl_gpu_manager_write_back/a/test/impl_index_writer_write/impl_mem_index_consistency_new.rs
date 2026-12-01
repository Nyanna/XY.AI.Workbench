#[cfg(test)]
use crate::n::impl_gpu_manager_write_back::a::impl_index_writer_write::tests::mem_index_consistency::MemIndexConsistency;
use crate::b::payload_index::PayloadIndex;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::collections::BTreeMap;
use std::sync::Mutex;

impl MemIndexConsistency {
    pub(crate) fn new() -> Self {
        MemIndexConsistency {
            state: Mutex::new((0, BTreeMap::new())),
            signal: StampSignal::new(Stamp(0)),
        }
    }
}
