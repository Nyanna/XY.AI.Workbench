use crate::a::lock::lock;
use crate::m::gpu_manager::GpuManager;
use crate::o::kernel_slot::KernelSlot;
use std::iter::IntoIterator;
use std::vec::Vec;

impl GpuManager {
    /// Gives up kernel slots that will not be committed. Their reservations stay invisible and
    /// expire in the segment writer.
    pub(crate) fn abandon_kernel_slots(&self, slots: Vec<KernelSlot>) {
        let mut state = lock(&self.inner.state);
        for slot in slots {
            if slot.placement.in_flight {
                state.in_flight.remove(&slot.entry);
            }
        }
    }
}
