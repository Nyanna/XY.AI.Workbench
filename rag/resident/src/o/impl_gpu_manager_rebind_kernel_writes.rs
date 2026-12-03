use crate::a::lock::lock;
use crate::b::embedding_write::EmbeddingWrite;
use crate::b::slot_ref::SlotRef;
use crate::c::entry_ref_fn::entry_ref;
use crate::e::update_applier::UpdateApplier;
use crate::m::gpu_manager::GpuManager;
use std::cmp::PartialEq;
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
