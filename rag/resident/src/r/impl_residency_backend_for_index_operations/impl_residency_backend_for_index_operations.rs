use crate::f::ensure_report::EnsureReport;
use crate::a::ensure_summary::EnsureSummary;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::r::impl_residency_backend_for_index_operations::a::gap_report_types::GapReportTypes;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::b::publish_report::PublishReport;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::b::reconciliation::Reconciliation;
use crate::r::impl_residency_backend_for_index_operations::a::released_segment::ReleasedSegment;
use crate::e::residency_backend::ResidencyBackend;
use crate::d::scope::Scope;
use crate::a::segment_id::SegmentId;
use crate::b::slot_ref::SlotRef;
use crate::a::lock::lock;
use log::warn;
use std::convert::Into;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl ResidencyBackend for IndexOperations {
    fn ensure(&self, scope: &Scope) -> Result<EnsureSummary, String> {
        let report = self
            .load(|_, _| {
                let set = self.gpu.resolve_scope(scope)?;
                Ok(self.gpu.ensure(&set)?)
            })
            .map_err(|e| e.to_string())?;
        Ok(EnsureSummary {
            loaded: report.loaded.len() as u64,
            already_resident: report.already_resident.len() as u64,
            missing: report.absent_in_index.len() as u64,
            failed: report.failed.len() as u64,
        })
    }

    fn is_resident(&self, entry: EntryId) -> bool {
        self.gpu.slot_of(entry).is_some()
    }

    fn pending(&self) -> bool {
        self.gpu.signal_pending()
    }

    fn reconcile(&self) -> Result<Option<ReconcileSummary>, String> {
        let outcome = self
            .reconcile_iteration(|_, _| Ok(self.gpu.reconcile_iteration()?))
            .map_err(|e| e.to_string())?;
        Ok(
            outcome
                .map(|o| ReconcileSummary {
                    removed: o.reconciliation.removed.len() as u64,
                    reloaded: o.reloaded as u64,
                    current: o.reconciliation.current,
                }),
        )
    }

    fn run_gap(&self) -> usize {
        let published = {
            let _publish = lock(&self.publish);
            let report = self.publish_drained();
            if let Some(e) = &report.first_error {
                warn!("index_ops: publication in the gap failed: {e}");
            }
            report.published
        };
        let gap = self.gpu.run_gap();
        published + gap.slots_hidden + gap.reclaimed
    }

    fn shutdown(&self) -> Result<usize, String> {
        let _publish = lock(&self.publish);
        let report = self.publish_drained();
        if let Some(e) = &report.first_error {
            warn!("index_ops: publication at shutdown failed: {e}");
        }
        let mut released = 0;
        let mut first_error: Option<IndexOpError> = None;
        for id in self.gpu.segment_ids() {
            match self.gpu.release_segment(id) {
                Ok(_) => released += 1,
                Err(e) => {
                    warn!("index_ops: segment {} not released: {e}", id.0);
                    if first_error.is_none() {
                        first_error = Some(e.into());
                    }
                }
            }
        }
        match first_error {
            Some(e) => Err(e.to_string()),
            None => Ok(released),
        }
    }
}
