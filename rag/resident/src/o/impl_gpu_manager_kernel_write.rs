use crate::a::lock::lock;
use crate::b::embedding_write::EmbeddingWrite;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::m::gpu_manager::GpuManager;
use crate::m::impl_inner_state_place::a::target_placement::TargetPlacement;
use crate::o::kernel_slot::KernelSlot;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;

impl GpuManager {
    /// Address of a committed kernel slot once its segment is published. Ends the in-flight
    /// state of the entry either way.
    pub(crate) fn kernel_write(&self, slot: &KernelSlot) -> Result<EmbeddingWrite, GpuManagerError> {
        let mut state = lock(&self.inner.state);
        let segment = match slot.placement.target {
            TargetPlacement::Published(id) => Some(id),
            TargetPlacement::Unpublished(region) => state
                .records
                .iter()
                .find(|record| record.segment.region == region)
                .map(|record| record.id),
        };
        if slot.placement.in_flight {
            state.in_flight.remove(&slot.entry);
        }
        let segment = segment.ok_or_else(|| {
            GpuManagerError::Memory("the segment of the kernel slot is not published".into())
        })?;
        Ok(EmbeddingWrite { entry: slot.entry, segment, slot: slot.placement.reservation.slot })
    }
}
