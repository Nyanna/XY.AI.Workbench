use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device::FixtureDevice;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::device_bytes::device_bytes;
use std::iter::Iterator;
use std::ops::Index;

pub(crate) fn check_contents(f: &FixtureDevice, source: &MemSource, segment: &LoadedSegmentDeviceTransfer) {
    let data = device_bytes(&f.backend, segment);
    let base = segment.region.offset();
    for (slot, entry) in segment.entries.iter().enumerate() {
        let expected = source.vectors[entry.0 as usize].as_ref().unwrap();
        let start = (segment.bounds[slot] - base) as usize;
        let end = (segment.bounds[slot + 1] - base) as usize;
        assert!(end - start >= expected.len());
        assert_eq!(& data[start..start + expected.len()], & expected[..]);
    }
}
