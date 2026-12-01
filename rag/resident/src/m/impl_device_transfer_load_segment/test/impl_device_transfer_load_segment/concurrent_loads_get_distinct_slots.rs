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
use std::option::Option::Some;
use std::vec::Vec;
use tokio::join;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn concurrent_loads_get_distinct_slots() {
    let source = MemSource::uniform(16, 32, false);
    let Some(f) = fixtureDevice(source.clone(), 3, 64) else { return };
    let a = f.transfer.load_segment(idsDevice(0..8));
    let b = f.transfer.load_segment(idsDevice(8..16));
    let (a, b) = tokio::join!(a, b);
    assert_eq!(a.unwrap().entries_done, 8);
    assert_eq!(b.unwrap().entries_done, 8);
    let segments = f.sink.segments.lock().unwrap().clone();
    let mut all: Vec<EntryId> = segments
        .iter()
        .flat_map(|s| s.entries.clone())
        .collect();
    all.sort();
    assert_eq!(all, idsDevice(0..16));
    for segment in &segments {
        check_contents(&f, &source, segment);
    }
    free_all(&f);
}
