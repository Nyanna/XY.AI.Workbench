use crate::f::gpu_error::GpuError::IndexOp;
use crate::f::gpu_error::GpuError::UnknownIndex;
use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use std::clone::Clone;
use std::cmp::Ord;
use std::collections::HashSet;
use std::convert::From;
use std::default::Default;
use std::iter::Extend;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl GpuSubengine {
    /// Loads the entries into VRAM in batches of `upload_batch`.
    pub(crate) fn ensure_entries(
        &self,
        index: &IndexId,
        ids: &[EntryId],
    ) -> Result<EnsureReport, GpuError> {
        let memory = self
            .index_memory(index)
            .ok_or_else(|| UnknownIndex(index.clone()))?;
        let mut seen = HashSet::with_capacity(ids.len());
        let unique: Vec<EntryId> = ids
            .iter()
            .copied()
            .filter(|id| seen.insert(*id))
            .collect();
        let mut report = EnsureReport::default();
        for chunk in unique.chunks(self.cfg.upload_batch.max(1)) {
            let part = memory
                .ops
                .load(|_, _| {
                    memory
                        .gpu
                        .ensure(&EntrySet::from_ids(chunk.iter().map(|id| id.0)))
                        .map_err(IndexOpError::from)
                })
                .map_err(IndexOp)?;
            merge(&mut report, part);
        }
        Ok(report)
    }
}

pub(crate) fn merge(into: &mut EnsureReport, from: EnsureReport) {
    into.loaded.extend(from.loaded);
    into.already_resident.extend(from.already_resident);
    into.absent_in_index.extend(from.absent_in_index);
    into.failed.extend(from.failed);
    into.bytes_moved = into.bytes_moved.saturating_add(from.bytes_moved);
    into.segments_created = into.segments_created.saturating_add(from.segments_created);
}
