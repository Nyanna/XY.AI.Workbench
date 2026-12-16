use crate::c::placement::Placement::AlreadyPresent;
use crate::c::placement::Placement::Placed as PlacementPlaced;
use crate::e::gpu_manager_error::GpuManagerError::Arena;
use crate::a::entry_id::EntryId;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::c::loaded_entry::LoadedEntry;
use crate::b::payload_index::PayloadIndex;
use crate::b::placed::Placed;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
use crate::e::reconciler::Reconciler;
use crate::b::reconciliation::Reconciliation;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::a::segment_id::SegmentId;
use crate::a::shared_bytes::SharedBytes;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::d::update_queue::UpdateQueue;
use crate::e::load_entry::load_entry::load_entry;
use crate::a::lock::lock;
use log::warn;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl GpuManager {
    /// `Ok(None)`: the index no longer exists.
    pub(crate) fn reconcile_iteration(
        &self,
    ) -> Result<Option<ReconcileOutcome>, GpuManagerError> {
        let inner = &*self.inner;
        let index = inner.index()?;
        let updates = inner.services.updates();
        let (reconciliation, removed, reload) = {
            let mut guard = lock(&inner.reconciler);
            let reconciler = guard.get_or_insert_with(|| Reconciler::new(&index));
            let directory = lock(inner.services.residency());
            let Some(reconciliation) = reconciler.reconcile(&directory) else {
                return Ok(None);
            };
            let removed: Vec<(EntryId, Option<ResidentReconcile>)> = reconciliation
                .removed
                .iter()
                .map(|id| (*id, directory.get(*id)))
                .collect();
            let reload: Vec<(EntryId, Option<ResidentReconcile>)> = reconciliation
                .reload
                .iter()
                .map(|id| (*id, directory.get(*id)))
                .collect();
            (reconciliation, removed, reload)
        };
        let mut outcome = ReconcileOutcome {
            reconciliation,
            queued_unbinds: 0,
            reloaded: 0,
            skipped_pending: 0,
            failed: 0,
        };
        for (id, resident) in removed {
            if let Some(resident) = resident {
                self.queue_unbind(id, resident);
                outcome.queued_unbinds += 1;
            }
        }
        let mut exhausted = false;
        for chunk in reload.chunks(LOAD_CHUNK) {
            let mut loaded = Vec::with_capacity(chunk.len());
            for (id, resident) in chunk {
                let Some(resident) = resident else {
                    continue;
                };
                if updates.contains(*id) {
                    outcome.skipped_pending += 1;
                    continue;
                }
                if exhausted {
                    outcome.failed += 1;
                    continue;
                }
                loaded.push((*id, *resident, load_entry(&*index, *id)));
            }
            let _place = lock(&inner.place_lock);
            for (id, resident, entry) in loaded {
                let Some(entry) = entry else {
                    self.queue_unbind(id, resident);
                    outcome.queued_unbinds += 1;
                    continue;
                };
                let vector: &[u8] = &entry.payload.vector;
                let Ok(tokens) = inner.validate_vector(vector.len()) else {
                    outcome.failed += 1;
                    continue;
                };
                match inner.place(id, vector, tokens, entry.stamp, false) {
                    Ok(PlacementPlaced(placed)) => {
                        outcome.reloaded += 1;
                        if placed.segment != Some(resident.slot.segment) {
                            inner.retire(resident.slot, id);
                        }
                    }
                    Ok(AlreadyPresent) => {}
                    Err(Arena(_)) => {
                        exhausted = true;
                        outcome.failed += 1;
                    }
                    Err(e) => {
                        warn!(
                            "gpu_manager reconcile: entry {} not reloaded: {e}", id.0
                        );
                        outcome.failed += 1;
                    }
                }
            }
        }
        {
            let _place = lock(&inner.place_lock);
            inner.report_unpublished();
        }
        Ok(Some(outcome))
    }
}

pub(crate) const LOAD_CHUNK: usize = 64;
