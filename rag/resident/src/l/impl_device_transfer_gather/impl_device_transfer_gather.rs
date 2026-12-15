use crate::a::advice::AdviceAdvice;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::b::byte_range::ByteRange;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::entry_id::EntryId;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::host_source::HostSource;
use crate::d::index::Index;
use crate::e::index_arena_source::IndexArenaSource;
use crate::b::index_error::IndexError;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::e::memory_backend::MemoryBackend;
use crate::l::impl_device_transfer_gather::a::pack_error::PackError;
use crate::l::impl_device_transfer_gather::a::packed_run::PackedRun;
use crate::b::payload_index::PayloadIndex;
use crate::b::region_handle::RegionHandle;
use crate::a::shared_bytes::SharedBytes;
use crate::a::slot_id::SlotId;
use crate::h::slot_lease::SlotLease;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use crate::a::stamp::Stamp;
use crate::a::transfer_config::TransferConfig;
use crate::a::transfer_report::TransferReport;
use crate::d::build_segment::build_segment;
use crate::e::capture_stamps::capture_stamps;
use crate::e::fetch_ranges::fetch_ranges;
use crate::f::h2d::h2d;
use crate::l::impl_device_transfer_gather::b::pack_run::pack_run::pack_run;
use crate::l::impl_device_transfer_gather::b::write_slot::write_slot::write_slot;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::mem::drop;
use std::option::Option::None;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::advice::AdviceAdvice::Random;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::b::host_source::HostSource::Pageable;
use crate::e::device_transfer_error::DeviceTransferError::ArenaExhausted;
use crate::e::device_transfer_error::DeviceTransferError::Backend;
use crate::e::device_transfer_error::DeviceTransferError::GatherNoProgress;
use crate::l::impl_device_transfer_gather::a::pack_error::PackError::Exhausted;
use std::slice::from_raw_parts;

impl DeviceTransfer {
    pub(crate) fn gather(
        &self,
        entries: &[EntryId],
    ) -> Result<TransferReport, DeviceTransferError> {
        let index = self.source.index();
        let stamps = capture_stamps(index, entries);
        if let Ok(ranges) = fetch_ranges(index, entries[0], entries[entries.len() - 1]) {
            for range in &ranges {
                self.advise(Random, range.offset, range.len);
            }
        }
        let items: Vec<(EntryId, Option<Stamp>)> = entries
            .iter()
            .copied()
            .zip(stamps.iter().copied())
            .collect();
        let align = self.config.align;
        let slot_size = self.ring.slot_size() as u64;
        let mut report = TransferReport::default();
        let mut pending: Option<SharedBytes> = None;
        let mut rest = &items[..];
        while !rest.is_empty() {
            let mut lease = self.lease_slot()?;
            let slot = lease.slot;
            let run = pack_run(
                    rest,
                    &mut pending,
                    slot_size,
                    align,
                    |id| index.read(id).vector,
                    |from, to, bytes| write_slot(&self.ring, slot, from, to, bytes),
                )
                .map_err(|e| match e {
                    Exhausted => ArenaExhausted,
                    PackError::Staging(e) => DeviceTransferError::Staging(e),
                })?;
            let done = run.done();
            if done == 0 {
                return Err(GatherNoProgress);
            }
            rest = &rest[done..];
            report.entries_done += done;
            if run.end == 0 {
                drop(lease);
                continue;
            }
            let ptr = self.ring.payload_ptr(slot).map_err(DeviceTransferError::Staging)?;
            let region = self
                .backend
                .allocate(IndexSegments, run.end, align)
                .map_err(Backend)?;
            let data = unsafe {
                from_raw_parts(ptr as *const u8, run.end as usize)
            };
            let event = match self.backend.upload(&region, Pageable(data)) {
                Ok(event) => event,
                Err(e) => {
                    self.free_region(&region);
                    return Err(Backend(e));
                }
            };
            lease.hand_over();
            if let Err(e) = self.ring.begin_transfer(slot, event.clone()) {
                self.free_region_deferred(&region, event);
                return Err(DeviceTransferError::Staging(e));
            }
            if let Err(cause) = event.wait() {
                self.free_region_deferred(&region, event);
                return Err(h2d(cause));
            }
            let segment = build_segment(
                region,
                run.entries,
                &run.stamps,
                &run.offsets,
                run.end,
            );
            self.deliver(segment)?;
            report.bytes += run.end;
            report.segments += 1;
        }
        Ok(report)
    }
}
