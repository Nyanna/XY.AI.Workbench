use crate::b::embedding_write::EmbeddingWrite;
use crate::a::entry_id::EntryId;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
use crate::h::kernel_slot::KernelSlot;
use crate::g::record::RecordRecord;
use crate::b::region_handle::RegionHandle;
use crate::c::reservation::Reservation;
use crate::g::reserved_placement::ReservedPlacement;
use crate::c::segment::Segment;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::j::state_state::StateState;
use crate::c::target_placement::TargetPlacement;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::convert::Into;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::target_placement::TargetPlacement::Published;
use crate::c::target_placement::TargetPlacement::Unpublished;
use crate::e::gpu_manager_error::GpuManagerError::Memory;

impl GpuManager {
    /// Address of a committed kernel slot once its segment is published. Ends the in-flight
    /// state of the entry either way.
    pub(crate) fn kernel_write(&self, slot: &KernelSlot) -> Result<EmbeddingWrite, GpuManagerError> {
        let mut state = lock(&self.inner.state);
        let segment = match slot.placement.target {
            Published(id) => Some(id),
            Unpublished(region) => state
                .records
                .iter()
                .find(|record| record.segment.region == region)
                .map(|record| record.id),
        };
        if slot.placement.in_flight {
            state.in_flight.remove(&slot.entry);
        }
        let segment = segment.ok_or_else(|| {
            Memory("the segment of the kernel slot is not published".into())
        })?;
        Ok(EmbeddingWrite { entry: slot.entry, segment, slot: slot.placement.reservation.slot })
    }
}
