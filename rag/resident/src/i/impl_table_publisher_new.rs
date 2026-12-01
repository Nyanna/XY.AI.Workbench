use crate::h::table_publisher::TablePublisher;
use crate::g::table_swap::TableSwap;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Mutex;

impl TablePublisher {
    pub(crate) fn new(swap: Arc<TableSwap>) -> TablePublisher {
        TablePublisher {
            swap,
            apply_lock: Mutex::new(()),
            pending: Mutex::new(VecDeque::new()),
            gap_lock: Mutex::new(()),
        }
    }
}
