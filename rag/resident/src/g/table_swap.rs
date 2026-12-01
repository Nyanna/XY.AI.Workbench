use crate::f::allocator::Allocator;
use crate::d::published::Published;
use crate::c::retired_table::RetiredTable;
use crate::a::root_slot::RootSlot;
use crate::c::table_sink::TableSink;
use crate::c::tracker::Tracker;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct TableSwap {
    pub(crate) allocator: Arc<Allocator>,
    pub(crate) sink: Arc<dyn TableSink>,
    pub(crate) root: Arc<dyn RootSlot>,
    pub(crate) publish_lock: Mutex<()>,
    pub(crate) state: Mutex<Published>,
    pub(crate) tracker: Mutex<Tracker>,
    pub(crate) retired: Mutex<Vec<RetiredTable>>,
}

#[cfg(test)]
#[path = "test/table_swap.rs"]
mod tests;
