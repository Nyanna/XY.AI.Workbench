use crate::b::embedding_write::EmbeddingWrite;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::d::index::Index;
use crate::l::inner_state::InnerState;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::m::slot_updates::SlotUpdates;
use crate::a::stamp::Stamp;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
use crate::d::update_queue::UpdateQueue;
use crate::c::entry_ref_fn::entry_ref;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::ops::Deref;
use std::option::Option::Some;
use std::result::Result::Ok;

impl GpuManager {
    /// After the communication slot wrote kernel-built entries into the index: an entry that was
    /// already resident in another slot moves to its new slot with the stamp of that write, the
    /// old slot is retired. Returns the number of moved entries.
    pub(crate) fn rebind_kernel_writes(&self, writes: &[EmbeddingWrite]) -> usize {
        let inner = &*self.inner;
        let Ok(index) = inner.index() else {
            return 0;
        };
        let updates = inner.services.updates();
        let residency = lock(inner.services.residency());
        let mut moved = 0;
        for write in writes {
            let slot = SlotRef { segment: write.segment, slot: write.slot };
            let Some(previous) = residency.get(write.entry) else {
                continue;
            };
            if previous.slot == slot || index.stamp(write.entry) != Some(previous.stamp) {
                continue;
            }
            inner.retire(previous.slot, write.entry);
            updates.push_bind(entry_ref(write.entry), slot, previous.stamp);
            moved += 1;
        }
        if moved > 0 {
            self.slot_updates().apply(&residency);
        }
        moved
    }
}
