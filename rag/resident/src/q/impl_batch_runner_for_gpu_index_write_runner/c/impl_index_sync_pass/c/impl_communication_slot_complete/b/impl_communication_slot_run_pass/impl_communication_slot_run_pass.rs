use crate::l::communication_slot::CommunicationSlot;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::a::defer_reason::DeferReason;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::drained::Drained;
use crate::b::embedding_write::EmbeddingWrite;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::d::index::Index;
use crate::b::kernel_hit::KernelHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::a::log_target_communication_slot::LOG_TARGETCommunicationSlot;
use crate::i::manifest::Manifest;
use crate::j::mapping_snapshot::MappingSnapshot;
use crate::c::queue_consumer::QueueConsumer;
use crate::a::readback_error::ReadbackError;
use crate::d::residency_directory::ResidencyDirectory;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::resolution_hit::ResolutionHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
use crate::a::stamp::Stamp;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::write_step::WriteStep;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::process_write::process_write;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::resolve_hits::resolve_hits;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::a::defer_reason::DeferReason::UnmappedAddress;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::write_step::WriteStep::Applied;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::write_step::WriteStep::Failed;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::write_step::WriteStep::Skipped;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::write_step::WriteStep::Unmapped;
use log::debug;
use std::cmp::Ord;
use std::default::Default;
use std::iter::Extend;
use std::iter::Iterator;
use std::mem::take;
use std::ops::Deref;
use std::option::Option::Some;
use std::vec::Vec;

impl CommunicationSlot {
    pub(crate) fn run_pass(
        &mut self,
        batch: &Manifest,
        snap: &MappingSnapshot,
        index: &dyn Index,
        updates: &mut dyn UpdateApplier,
        residency: &ResidencyDirectory,
    ) -> SlotOutput {
        let mut report = SlotReport {
            write_queue_depth: self.consumer.write_depth(),
            hit_queue_depth: self.consumer.hit_depth(),
            ..SlotReport::default()
        };
        let drained = self.consumer.drain();
        let mut work = take(&mut self.deferred);
        work.extend(drained.writes);
        let mut buf: Vec<u8> = Vec::new();
        let mut remaining: Vec<EmbeddingWrite> = Vec::new();
        for (i, w) in work.iter().enumerate() {
            let step = process_write(
                w,
                &snap.current,
                &*self.dir,
                &*self.readback,
                index,
                residency,
                &mut buf,
            );
            match step {
                Applied(len) => {
                    report.writes_applied += 1;
                    report.progress_bytes += len.max(1) as u64;
                }
                Skipped => {
                    report.writes_skipped += 1;
                    report.progress_bytes += 1;
                }
                Failed(len) => {
                    report.writes_failed += 1;
                    report.progress_bytes += len.max(1) as u64;
                }
                Unmapped => {
                    report.defer_reason = Some(UnmappedAddress(*w));
                    remaining.extend_from_slice(&work[i..]);
                    break;
                }
                WriteStep::Readback(e) => {
                    report.defer_reason = Some(DeferReason::Readback(e));
                    remaining.extend_from_slice(&work[i..]);
                    break;
                }
            }
        }
        report.writes_deferred = remaining.len();
        self.deferred = remaining;
        let resolution = resolve_hits(
            batch,
            &snap.current,
            snap.previous.as_deref(),
            &*self.dir,
            &drained.hits,
        );
        report.hits_discarded = resolution.discarded;
        let mut hits: Vec<ResolvedHit> = Vec::with_capacity(resolution.hits.len());
        for mut hit in resolution.hits {
            if index.stamp(hit.entry.entry).is_none() {
                report.hits_discarded += 1;
                continue;
            }
            if updates.is_pending(hit.entry.entry) {
                hit.stale = true;
            }
            hits.push(hit);
        }
        report.hits_resolved = hits.len();
        report.hits_stale = hits.iter().filter(|h| h.stale).count();
        report.update_queue_depth = updates.depth();
        report.updates_applied = updates.apply(residency).applied;
        debug!(
            target : LOG_TARGETCommunicationSlot,
            "pass writes applied={} skipped={} failed={} deferred={} hits resolved={} discarded={} stale={} \
             depths write={} hit={} update={} updates_applied={}",
            report.writes_applied, report.writes_skipped, report.writes_failed, report
            .writes_deferred, report.hits_resolved, report.hits_discarded, report
            .hits_stale, report.write_queue_depth, report.hit_queue_depth, report
            .update_queue_depth, report.updates_applied
        );
        SlotOutput { hits, report }
    }
}
