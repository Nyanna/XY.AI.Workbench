use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::c::deferred_segment::DeferredSegment;
use crate::a::epoch::Epoch;
use crate::b::region_handle::RegionHandle;
use crate::g::segment_arena::SegmentArena;
use crate::e::state_segment::StateSegment;
use log::warn;
use std::borrow::Borrow;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;
use std::mem::take;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn reclaim(&self, min_reader_epoch: Epoch) -> usize {
        let mut st = self.lock();
        let (due, kept): (Vec<_>, Vec<_>) = take(&mut st.deferred)
            .into_iter()
            .partition(|d| d.epoch <= min_reader_epoch);
        st.deferred = kept;
        let mut freed = 0;
        for d in due {
            match self.alloc().free(&d.region) {
                Ok(()) => freed += 1,
                Err(e) => {
                    warn!(
                        "deferred region at offset {} already gone: {e}", d.region
                        .offset()
                    )
                }
            }
        }
        freed
    }
}
