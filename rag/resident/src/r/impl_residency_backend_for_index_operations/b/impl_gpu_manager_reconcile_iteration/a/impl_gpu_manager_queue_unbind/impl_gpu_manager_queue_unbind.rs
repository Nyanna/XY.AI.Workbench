use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::d::update_queue::UpdateQueue;
use crate::c::entry_ref_fn::entry_ref;

impl GpuManager {
    pub(crate) fn queue_unbind(&self, id: EntryId, resident: ResidentReconcile) {
        self.inner
            .services
            .updates()
            .push_unbind(entry_ref(id), resident.slot, resident.stamp);
        self.inner.retire(resident.slot, id);
    }
}
