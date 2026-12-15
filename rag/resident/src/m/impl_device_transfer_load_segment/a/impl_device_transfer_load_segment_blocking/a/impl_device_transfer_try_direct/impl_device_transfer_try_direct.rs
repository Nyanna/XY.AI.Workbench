use crate::a::advice::AdviceAdvice;
use crate::b::arena_bytes::ArenaBytes;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::b::byte_range::ByteRange;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::m::impl_device_transfer_load_segment::a::impl_device_transfer_load_segment_blocking::a::impl_device_transfer_try_direct::a::direct_plan::DirectPlan;
use crate::a::entry_id::EntryId;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::host_source::HostSource;
use crate::e::index_arena_source::IndexArenaSource;
use crate::b::index_error::IndexError;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::a::stamp::Stamp;
use crate::a::transfer_config::TransferConfig;
use crate::a::transfer_report::TransferReport;
use crate::d::build_segment::build_segment;
use crate::e::capture_stamps::capture_stamps;
use crate::e::fetch_ranges::fetch_ranges;
use crate::f::h2d::h2d;
use crate::m::impl_device_transfer_load_segment::a::impl_device_transfer_load_segment_blocking::a::impl_device_transfer_try_direct::b::plan_direct::plan_direct;
use log::debug;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::advice::AdviceAdvice::Sequential;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::e::device_transfer_error::DeviceTransferError::Backend;

impl DeviceTransfer {
    /// `Ok(None)` when the entries are not directly copyable.
    pub(crate) fn try_direct(
        &self,
        entries: &[EntryId],
    ) -> Result<Option<TransferReport>, DeviceTransferError> {
        let index = self.source.index();
        let n = entries.len();
        let ranges = match fetch_ranges(index, entries[0], entries[n - 1]) {
            Ok(ranges) => ranges,
            Err(e) => {
                debug!("direct copy not possible, using gather path: {e}");
                return Ok(None);
            }
        };
        let Some(plan) = plan_direct(&ranges, entries, self.config.align) else {
            debug!(
                "direct copy not possible, using gather path: ranges not directly copyable"
            );
            return Ok(None);
        };
        let range = plan.range;
        let bytes = match self.source.range_bytes(&range) {
            Ok(bytes) if bytes.len() as u64 == range.len => bytes,
            Ok(bytes) => {
                debug!(
                    "direct copy not possible, using gather path: range yields {} of {} bytes",
                    bytes.len(), range.len
                );
                return Ok(None);
            }
            Err(e) => {
                debug!("direct copy not possible, using gather path: {e}");
                return Ok(None);
            }
        };
        self.advise(Sequential, range.offset, range.len);
        let stamps = capture_stamps(index, entries);
        let region = self
            .backend
            .allocate(IndexSegments, range.len, self.config.align)
            .map_err(Backend)?;
        let event = match self.backend.upload(&region, bytes.host_source()) {
            Ok(event) => event,
            Err(e) => {
                self.free_region(&region);
                return Err(Backend(e));
            }
        };
        if let Err(cause) = event.wait() {
            self.free_region_deferred(&region, event);
            return Err(h2d(cause));
        }
        let offsets: Vec<u64> = (0..n as u64).map(|i| i * plan.stride).collect();
        let segment = build_segment(
            region,
            entries.to_vec(),
            &stamps,
            &offsets,
            range.len,
        );
        self.deliver(segment)?;
        Ok(
            Some(TransferReport {
                bytes: range.len,
                segments: 1,
                entries_done: n,
            }),
        )
    }
}
