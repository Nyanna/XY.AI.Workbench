use crate::a::entry_id::EntryId;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::lock::lock;
use std::option::Option::Some;
use std::option::Option;

impl GpuManager {
    pub(crate) fn slot_of(&self, id: EntryId) -> Option<SlotRef> {
        let resident = lock(self.inner.services.residency()).get(id)?;
        Some(resident.slot)
    }
}
