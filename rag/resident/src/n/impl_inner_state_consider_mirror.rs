use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::d::update_queue::UpdateQueue;
use crate::c::entry_ref_fn::entry_ref;
use std::option::Option::Some;

impl InnerState {
    /// Queues a Bind for an entry whose slot was filled on the device and which was just
    /// written to the index with `stamp`.
    pub(crate) fn consider_mirror(
        &self,
        directory: &ResidencyDirectory,
        id: EntryId,
        stamp: Stamp,
    ) {
        let updates = self.services.updates();
        if directory.get(id).is_some() || updates.contains(id) {
            return;
        }
        if let Some(slot) = self.find_valid_slot(id) {
            updates.push_bind(entry_ref(id), slot, stamp);
        }
    }
}
