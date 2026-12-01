#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::collect_sink::CollectSink;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device::FixtureDevice;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::a::transfer_report::TransferReport;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::check_contents::check_contents;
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
fn gather_when_no_range_access() {
    let source = MemSource::uniform(8, 32, false);
    let Some(f) = fixtureDevice(source.clone(), 2, 64) else { return };
    let report = f.transfer.load_segment_blocking(&idsDevice(0..8)).unwrap();
    assert_eq!(report, TransferReport { bytes : 256, segments : 4, entries_done : 8 });
    let segments = f.sink.segments.lock().unwrap().clone();
    assert_eq!(segments.len(), 4);
    for (i, segment) in segments.iter().enumerate() {
        assert_eq!(segment.entries, idsDevice(2 * i as u64..2 * i as u64 + 2));
        assert_eq!(segment.bounds.len(), 3);
        assert_eq!(segment.bounds[1] - segment.bounds[0], 32);
        assert_eq!(segment.bounds[2] - segment.bounds[1], 32);
        check_contents(&f, &source, segment);
    }
    free_all(&f);
}
