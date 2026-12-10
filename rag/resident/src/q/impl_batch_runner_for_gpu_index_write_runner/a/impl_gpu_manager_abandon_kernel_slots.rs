use crate::a::entry_id::EntryId;
use crate::m::gpu_manager::GpuManager;
use crate::l::inner_state::InnerState;
use crate::h::kernel_slot::KernelSlot;
use crate::g::reserved_placement::ReservedPlacement;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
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
