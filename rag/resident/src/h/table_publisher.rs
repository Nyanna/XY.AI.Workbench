use crate::a::epoch::Epoch;
use crate::b::mapping_change::MappingChange;
use crate::g::table_swap::TableSwap;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct TablePublisher {
    pub(crate) swap: Arc<TableSwap>,
    pub(crate) apply_lock: Mutex<()>,
    pub(crate) pending: Mutex<VecDeque<(Epoch, MappingChange)>>,
    pub(crate) gap_lock: Mutex<()>,
}

#[cfg(test)]
#[path = "test/table_publisher.rs"]
mod tests;
