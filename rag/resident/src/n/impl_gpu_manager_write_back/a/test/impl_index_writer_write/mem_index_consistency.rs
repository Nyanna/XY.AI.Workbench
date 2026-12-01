use crate::b::payload_index::PayloadIndex;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct MemIndexConsistency {
    pub(crate) state: Mutex<(u64, BTreeMap<u64, (Stamp, PayloadIndex)>)>,
    pub(crate) signal: Arc<StampSignal>,
}
