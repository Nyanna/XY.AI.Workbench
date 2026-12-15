use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::epoch::Epoch;
use crate::d::published::Published;
use crate::b::region_handle::RegionHandle;
use crate::c::retired_table::RetiredTable;
use crate::a::root_slot::RootSlot;
use crate::c::segment_table::SegmentTable;
use crate::c::table_sink::TableSink;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::a::lock::lock;
use log::info;
use log::warn;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::c::table_swap_error::TableSwapError::Allocation;
use crate::c::table_swap_error::TableSwapError::StaleMapping;
use crate::c::table_swap_error::TableSwapError::Write;

impl TableSwap {
    /// Publishes `table`; returns the new published epoch. The table content is
    /// visible to the device before the root is stored.
    pub(crate) fn publish(&self, table: SegmentTable) -> Result<Epoch, TableSwapError> {
        let _serial = lock(&self.publish_lock);
        let published = lock(&self.state).epoch;
        let expected = published.saturating_add(1);
        if table.epoch() != expected {
            return Err(StaleMapping {
                expected,
                got: table.epoch(),
            });
        }
        let bytes = table.encode();
        let region = self
            .allocator
            .allocate(bytes.len() as u64)
            .map_err(Allocation)?;
        if let Err(text) = self.sink.write_visible(&region, &bytes) {
            if let Err(e) = self.allocator.free(&region) {
                warn!(
                    "table region at offset {} not freed after failed write: {e}", region
                    .offset()
                );
            }
            return Err(Write(text));
        }
        let epoch = table.epoch();
        let segment_count = table.len();
        let table = Arc::new(table);
        {
            let mut state = lock(&self.state);
            self.root.store_release(region.offset());
            let previous = state.region.replace(region);
            state.table = Some(table);
            state.epoch = epoch;
            if let Some(old) = previous {
                lock(&self.retired)
                    .push(RetiredTable {
                        region: old,
                        retire_epoch: epoch,
                    });
            }
        }
        info!(
            "table published: epoch={epoch} segments={segment_count} offset={}", region
            .offset()
        );
        Ok(epoch)
    }
}
