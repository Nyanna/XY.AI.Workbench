use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::c::deferred_eviction::DeferredEviction;
use crate::a::epoch::Epoch;
use crate::i::eviction::Eviction;
use crate::a::index_id::IndexId;
use crate::b::region_handle::RegionHandle;
use crate::e::state_eviction::StateEviction;
use crate::a::lock::lock;
use log::warn;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::take;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;

impl Eviction {
    /// Releases deferred regions with `epoch <= min_reader_epoch`; returns the
    /// number of regions freed. Entries whose release fails are dropped too.
    pub(crate) fn reclaim(&self, min_reader_epoch: Epoch) -> usize {
        let ready = {
            let mut st = lock(&self.state);
            let (ready, kept): (Vec<DeferredEviction>, Vec<DeferredEviction>) = take(
                    &mut st.deferred,
                )
                .into_iter()
                .partition(|d| d.epoch <= min_reader_epoch);
            st.deferred = kept;
            ready
        };
        let mut freed = 0;
        for d in ready {
            let result = self
                .allocators
                .allocator_for(&d.region)
                .and_then(|a| a.free(&d.region));
            match result {
                Ok(()) => freed += 1,
                Err(e) => {
                    warn!(
                        "eviction index={} region offset={} not freed: {e}", self.index,
                        d.region.offset()
                    )
                }
            }
        }
        freed
    }
}
