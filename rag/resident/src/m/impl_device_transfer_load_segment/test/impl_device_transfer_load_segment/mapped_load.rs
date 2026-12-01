use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::collect_sink::CollectSink;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device::FixtureDevice;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::b::region_handle::RegionHandle;
use crate::a::transfer_report::TransferReport;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device_fn::fixtureDevice;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::free_all::free_all;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::ids_device::idsDevice;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;

#[test]
fn mapped_load() {
    let source = MemSource::uniform(3, 20, false);
    let Some(f) = fixtureDevice(source.clone(), 2, 64) else { return };
    if f.backend.mapped_device_addr().is_none() {
        return;
    }
    let report = f.transfer.load_mapped_blocking(&idsDevice(0..3)).unwrap();
    assert_eq!(report, TransferReport { bytes : 84, segments : 1, entries_done : 3 });
    let segments = f.sink.segments.lock().unwrap().clone();
    assert_eq!(segments.len(), 1);
    let segment = &segments[0];
    assert_eq!(segment.region.arena(), ArenaKind::MappedHost);
    let base = segment.region.offset();
    assert_eq!(segment.bounds, vec![base, base + 32, base + 64, base + 84]);
    for (slot, entry) in segment.entries.iter().enumerate() {
        let mut buf = vec![0u8; 20];
        f.backend
            .mapped_read(
                &segment.region,
                (segment.bounds[slot] - base) as usize,
                &mut buf,
            )
            .unwrap();
        assert_eq!(buf, source.vectors[entry.0 as usize].clone().unwrap());
    }
    free_all(&f);
}
