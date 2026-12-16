use crate::e::gpu_manager_error::GpuManagerError::SlotWrite;
use crate::d::event::Event;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::kernel_slot::KernelSlot;
use crate::c::reservation::Reservation;
use crate::g::reserved_placement::ReservedPlacement;
use crate::f::segment_writer::SegmentWriter;
use crate::d::write_error::WriteError;
use std::result::Result;

impl GpuManager {
    /// Makes a kernel-written slot valid; `event` is the completed event of the kernel write.
    pub(crate) fn commit_kernel_slot(
        &self,
        slot: &KernelSlot,
        event: &Event,
    ) -> Result<(), GpuManagerError> {
        slot.placement
            .writer
            .commit(&slot.placement.reservation, event)
            .map_err(SlotWrite)
    }
}
