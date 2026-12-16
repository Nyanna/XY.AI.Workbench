use crate::b::embedding_write::EmbeddingWrite;
use crate::a::entry_id::EntryId;
use crate::d::event::Event;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::l::inner_state::InnerState;
use crate::h::kernel_slot::KernelSlot;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl IndexOperations {
    /// Commits kernel-written slots after their write event completed, publishes their segments
    /// and returns, in input order, the address of each entry for the communication slot.
    pub(crate) fn settle_kernel_slots(
        &self,
        slots: Vec<KernelSlot>,
        event: &Event,
    ) -> Vec<(EntryId, Result<EmbeddingWrite, String>)> {
        let mut settled = Vec::with_capacity(slots.len());
        let mut committed = Vec::with_capacity(slots.len());
        for slot in slots {
            let entry = slot.entry;
            match self.gpu.commit_kernel_slot(&slot, event) {
                Ok(()) => {
                    committed.push((settled.len(), slot));
                    settled.push((entry, Err(String::new())));
                }
                Err(e) => {
                    settled.push((entry, Err(e.to_string())));
                    self.gpu.abandon_kernel_slots(vec![slot]);
                }
            }
        }
        self.gpu.inner.report_unpublished();
        let published = self.publish_pending();
        for (position, slot) in committed {
            settled[position].1 = self
                .gpu
                .kernel_write(&slot)
                .map_err(|e| match &published {
                    Err(publish) => format!("{e}: {publish}"),
                    Ok(_) => e.to_string(),
                });
        }
        settled
    }
}
