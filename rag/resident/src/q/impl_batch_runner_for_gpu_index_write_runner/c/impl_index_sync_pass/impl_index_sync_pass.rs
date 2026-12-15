use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::b::embedding_write::EmbeddingWrite;
use crate::m::gpu_manager::GpuManager;
use crate::n::index_sync::IndexSync;
use crate::i::manifest::Manifest;
use crate::j::mapping_snapshot::MappingSnapshot;
use crate::k::mapping_source::MappingSource;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
use crate::a::lock::lock;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::drop;
use std::mem::take;
use std::ops::DerefMut;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl IndexSync {
    /// Reads back every announced write whose segment is mapped, writes it into the index store
    /// and binds its slot with the stamp of that write. Writes that cannot be applied yet stay
    /// announced for the next pass.
    pub(crate) fn pass(&self) -> Result<SlotReport, String> {
        let mut slot = lock(&self.slot);
        let manifest = slot.mapping.snapshot().current;
        let output = slot.complete(&manifest).map_err(|e| e.to_string())?;
        let deferred = slot.deferred.clone();
        drop(slot);
        let applied: Vec<EmbeddingWrite> = {
            let mut announced = lock(&self.announced);
            let (waiting, applied) = take(&mut *announced)
                .into_iter()
                .partition(|w| deferred.contains(w));
            *announced = waiting;
            applied
        };
        self.gpu.rebind_kernel_writes(&applied);
        Ok(output.report)
    }
}
