use crate::a::addr::Addr;
use crate::b::device_readback::DeviceReadback;
use crate::b::embedding_write::EmbeddingWrite;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::a::log_target_communication_slot::LOG_TARGETCommunicationSlot;
use crate::i::manifest::Manifest;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::readback_error::ReadbackError;
use crate::d::residency_directory::ResidencyDirectory;
use crate::f::segment_binding::SegmentBinding;
use crate::g::segment_directory::SegmentDirectory;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::a::shared_bytes::SharedBytes;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::stamp::Stamp;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::write_step::WriteStep;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::write_step::WriteStep::Applied;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::write_step::WriteStep::Failed;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::write_step::WriteStep::Readback;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::write_step::WriteStep::Skipped;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::write_step::WriteStep::Unmapped;
use log::debug;
use log::warn;
use std::cmp::PartialEq;
use std::convert::TryFrom;
use std::iter::Iterator;
use std::ops::IndexMut;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;

pub(crate) fn process_write(
    w: &EmbeddingWrite,
    current: &Manifest,
    dir: &dyn SegmentDirectory,
    readback: &dyn DeviceReadback,
    index: &dyn Index,
    residency: &ResidencyDirectory,
    buf: &mut Vec<u8>,
) -> WriteStep {
    let Some(spec) = current.segments().iter().find(|s| s.id() == w.segment) else {
        return Unmapped;
    };
    let Some(binding) = dir.binding(spec.id()) else {
        return Unmapped;
    };
    let Some(entry_ref) = binding.assignment.lookup(w.slot) else {
        return Skipped;
    };
    let (Ok(addr), Ok(range)) = (
        binding.assignment.device_addr(w.slot),
        binding.assignment.byte_range(w.slot),
    ) else {
        return Unmapped;
    };
    let Some(len) = range
        .end
        .checked_sub(range.start)
        .and_then(|l| usize::try_from(l).ok()) else {
        return Unmapped;
    };
    if len == 0 {
        return Skipped;
    }
    let entry = entry_ref.entry;
    if entry != w.entry {
        debug!(
            target : LOG_TARGETCommunicationSlot,
            "write entry {:?} differs from assignment {:?}; assignment wins", w.entry,
            entry
        );
    }
    buf.clear();
    buf.resize(len, 0);
    if let Err(e) = readback.read_back(addr, &mut buf[..len]) {
        return Readback(e);
    }
    let current_payload = index.read(entry);
    let payload = PayloadRef {
        vector: &buf[..len],
        meta: &current_payload.meta,
    };
    match index.write(entry, payload) {
        Ok(stamp) => {
            residency.set_known_stamp(entry, stamp);
            Applied(len)
        }
        Err(e) => {
            warn!(
                target : LOG_TARGETCommunicationSlot, "index write failed entry={:?} slot={:?}: {}",
                entry, w.slot, e
            );
            Failed(len)
        }
    }
}
