use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::entry_id::EntryId;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::d::index::Index;
use crate::e::index_arena_source::IndexArenaSource;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::e::memory_backend::MemoryBackend;
use crate::b::payload_index::PayloadIndex;
use crate::b::region_handle::RegionHandle;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::a::transfer_config::TransferConfig;
use crate::a::transfer_report::TransferReport;
use crate::a::align_up_device_transfer::align_upDeviceTransfer;
use crate::d::build_segment::build_segment;
use crate::e::capture_stamps::capture_stamps;
use log::warn;
use std::convert::TryFrom;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::e::device_transfer_error::DeviceTransferError::ArenaExhausted;
use crate::e::device_transfer_error::DeviceTransferError::Backend;

impl DeviceTransfer {
    /// `Ok(None)` when the gather path has to take over.
    pub(crate) fn try_mapped(
        &self,
        entries: &[EntryId],
    ) -> Result<Option<TransferReport>, DeviceTransferError> {
        if self.backend.mapped_device_addr().is_none() {
            warn!("mapped host memory unavailable, using gather path");
            return Ok(None);
        }
        let index = self.source.index();
        let align = self.config.align;
        let stamps = capture_stamps(index, entries);
        let mut present = Vec::new();
        let mut present_stamps = Vec::new();
        let mut offsets = Vec::new();
        let mut vectors = Vec::new();
        let mut cur = 0u64;
        for (&entry, &stamp) in entries.iter().zip(&stamps) {
            if stamp.is_none() {
                continue;
            }
            let vector = index.read(entry).vector;
            let Some(off) = align_upDeviceTransfer(cur, align) else {
                warn!("mapped layout overflows, using gather path");
                return Ok(None);
            };
            cur = off + vector.len() as u64;
            present.push(entry);
            present_stamps.push(stamp);
            offsets.push(off);
            vectors.push(vector);
        }
        let total = cur;
        if total == 0 {
            warn!("nothing to map, using gather path");
            return Ok(None);
        }
        let region = match self.backend.allocate(MappedHost, total, align) {
            Ok(region) => region,
            Err(e) => {
                warn!("mapped allocation failed, using gather path: {e}");
                return Ok(None);
            }
        };
        for (&off, vector) in offsets.iter().zip(&vectors) {
            let written = usize::try_from(off)
                .map_err(|_| ArenaExhausted)
                .and_then(|off| {
                    self.backend
                        .mapped_write(&region, off, vector)
                        .map_err(Backend)
                });
            if let Err(e) = written {
                self.free_region(&region);
                return Err(e);
            }
        }
        let segment = build_segment(region, present, &present_stamps, &offsets, total);
        self.deliver(segment)?;
        Ok(
            Some(TransferReport {
                bytes: total,
                segments: 1,
                entries_done: entries.len(),
            }),
        )
    }
}
