use crate::f::allocator::Allocator;
use crate::d::published::Published;
use crate::a::root_sentinel::ROOT_SENTINEL;
use crate::a::reader_id::ReaderId;
use crate::b::reader_state::ReaderState;
use crate::b::region_handle::RegionHandle;
use crate::c::retired_table::RetiredTable;
use crate::a::root_slot::RootSlot;
use crate::c::segment_table::SegmentTable;
use crate::c::table_sink::TableSink;
use crate::g::table_swap::TableSwap;
use crate::c::tracker::Tracker;
use std::collections::HashMap;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl TableSwap {
    /// Writes `ROOT_SENTINEL` into `root`; the published epoch starts at 0.
    pub(crate) fn new(
        allocator: Arc<Allocator>,
        sink: Arc<dyn TableSink>,
        root: Arc<dyn RootSlot>,
    ) -> TableSwap {
        root.store_release(ROOT_SENTINEL);
        TableSwap {
            allocator,
            sink,
            root,
            publish_lock: Mutex::new(()),
            state: Mutex::new(Published {
                epoch: 0,
                table: None,
                region: None,
            }),
            tracker: Mutex::new(Tracker {
                readers: HashMap::new(),
                next_id: 0,
            }),
            retired: Mutex::new(Vec::new()),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_table_swap_new.rs"]
mod tests;
