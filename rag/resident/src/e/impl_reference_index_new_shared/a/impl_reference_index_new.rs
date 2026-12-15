use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::b::payload_index::PayloadIndex;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::b::stamp_signal::StampSignal;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::RwLock;

impl ReferenceIndex {
    pub(crate) fn new(dtype: DTypeD) -> Self {
        Self {
            dtype,
            entries: RwLock::new(BTreeMap::new()),
            writer: Mutex::new(()),
            counter: StampCounter::new(),
            signal: StampSignal::new(Stamp(0)),
        }
    }
}
