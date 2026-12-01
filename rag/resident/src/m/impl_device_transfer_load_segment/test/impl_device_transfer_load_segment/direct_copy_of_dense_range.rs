use crate::a::arena_kind::ArenaKind;
use crate::b::binding::Binding;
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
use crate::b::region_handle::RegionHandle;
use crate::a::stamp::Stamp;
use crate::a::transfer_report::TransferReport;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::check_contents::check_contents;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device_fn::fixtureDevice;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::free_all::free_all;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::id_device::idDevice;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::ids_device::idsDevice;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn direct_copy_of_dense_range() {
    let source = MemSource::uniform(8, 32, true);
    let Some(f) = fixtureDevice(source.clone(), 2, 64) else { return };
    let unsorted: Vec<EntryId> = [3u64, 1, 0, 2, 7, 6, 5, 4, 3]
        .iter()
        .map(|&n| idDevice(n))
        .collect();
    let report = f.transfer.load_segment_blocking(&unsorted).unwrap();
    assert_eq!(report, TransferReport { bytes : 256, segments : 1, entries_done : 8 });
    let segments = f.sink.segments.lock().unwrap().clone();
    assert_eq!(segments.len(), 1);
    let segment = &segments[0];
    assert_eq!(segment.region.arena(), ArenaKind::IndexSegments);
    assert_eq!(segment.entries, idsDevice(0..8));
    let base = segment.region.offset();
    let expected: Vec<u64> = (0..=8).map(|i| base + i * 32).collect();
    assert_eq!(segment.bounds, expected);
    assert_eq!(segment.bindings.len(), 8);
    assert_eq!(segment.bindings[5].stamp, Stamp(6));
    check_contents(&f, &source, segment);
    free_all(&f);
}
