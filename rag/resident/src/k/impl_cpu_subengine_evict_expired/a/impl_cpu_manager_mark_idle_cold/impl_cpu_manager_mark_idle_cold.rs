use crate::h::attached_index::AttachedIndex;
use crate::i::cpu_manager::CpuManager;
use crate::a::index_id::IndexId;
use crate::g::index_residency::IndexResidency;
use crate::a::lock::lock;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::time::Instant;
use std::vec::Vec;

impl CpuManager {
    /// Marks idle residency ranges of every attached index as cold; returns the number of ranges.
    pub(crate) fn mark_idle_cold(&self, now: Instant) -> usize {
        let residencies: Vec<Arc<IndexResidency>> = lock(&self.attached)
            .values()
            .map(|e| Arc::clone(&e.residency))
            .collect();
        residencies.iter().map(|r| r.mark_idle_cold(now)).sum()
    }
}
