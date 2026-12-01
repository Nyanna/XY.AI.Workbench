use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::epoch::Epoch;
use crate::b::region_handle::RegionHandle;
use crate::c::retired_table::RetiredTable;
use crate::g::table_swap::TableSwap;
use crate::a::lock::lock;
use log::warn;
use std::cmp::Ord;
use std::ops::DerefMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;

impl TableSwap {
    /// Frees retired regions with `retire_epoch <= min(min_reader_epoch(), up_to)`.
    /// Returns how many regions were actually freed.
    pub(crate) fn reclaim(&self, up_to: Epoch) -> usize {
        let bound = self.min_reader_epoch().min(up_to);
        let mut retired = lock(&self.retired);
        let mut freed = 0;
        let mut kept = Vec::with_capacity(retired.len());
        for entry in retired.drain(..) {
            if entry.retire_epoch > bound {
                kept.push(entry);
                continue;
            }
            match self.allocator.free(&entry.region) {
                Ok(()) => freed += 1,
                Err(e) => {
                    warn!(
                        "retired table region at offset {} could not be freed: {e}",
                        entry.region.offset()
                    )
                }
            }
        }
        *retired = kept;
        freed
    }
}
