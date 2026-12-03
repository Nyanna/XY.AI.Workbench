use crate::d::event::Event;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::m::gpu_manager::GpuManager;
use crate::o::kernel_slot::KernelSlot;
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
            .map_err(GpuManagerError::SlotWrite)
    }
}
