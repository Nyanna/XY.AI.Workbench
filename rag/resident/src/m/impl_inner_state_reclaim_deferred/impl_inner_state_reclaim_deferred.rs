use crate::f::allocator::Allocator;
use crate::a::epoch::Epoch;
use crate::i::eviction::Eviction;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::j::manifest_store::ManifestStore;
use crate::e::readers::Readers;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::g::table_swap::TableSwap;
use crate::a::lock::lock;
use log::warn;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::DerefMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;
use crate::e::readers::Readers::None;
use std::mem::take;

impl InnerState {
    /// Reclaims memory that readers no longer reference; returns the number of regions.
    pub(crate) fn reclaim_deferred(&self) -> usize {
        let minimum = self.services.table_swap().min_reader_epoch();
        let mut count = self.services.eviction().reclaim(minimum);
        count += self.services.manifests().reclaim().len();
        let ready: Vec<(Segment, Epoch)> = {
            let mut deferred = lock(&self.deferred);
            let (ready, keep) = take(&mut *deferred)
                .into_iter()
                .partition(|(_, epoch)| *epoch <= minimum);
            *deferred = keep;
            ready
        };
        for (segment, _) in ready {
            match self.services.arena().release(&segment, None) {
                Ok(()) => count += 1,
                Err(e) => warn!("gpu_manager: deferred segment not released: {e}"),
            }
        }
        count
    }
}
