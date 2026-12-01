#[cfg(test)]
use crate::d::impl_stamp_signal_observer::tests::mem_index_index::MemIndexIndex;
use crate::b::payload_index::PayloadIndex;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::collections::BTreeMap;
use std::sync::Mutex;

impl MemIndexIndex {
    pub(crate) fn new() -> Self {
        MemIndexIndex {
            state: Mutex::new((0, BTreeMap::new())),
            signal: StampSignal::new(Stamp(0)),
        }
    }
}
