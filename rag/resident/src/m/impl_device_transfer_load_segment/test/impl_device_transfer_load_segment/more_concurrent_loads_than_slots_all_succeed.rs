use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::collect_sink::CollectSink;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::entry_id::EntryId;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device::FixtureDevice;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::a::transfer_report::TransferReport;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::check_contents::check_contents;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device_fn::fixtureDevice;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::free_all::free_all;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::ids_device::idsDevice;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::Some;
use std::vec::Vec;
use tokio::runtime::Builder;
use tokio::test;
use futures::future::join_all;

#[tokio::test]
async fn more_concurrent_loads_than_slots_all_succeed() {
    let source = MemSource::uniform(24, 32, false);
    let Some(f) = fixtureDevice(source.clone(), 1, 64) else { return };
    let loads: Vec<_> = (0..6u64)
        .map(|i| f.transfer.load_segment(idsDevice(4 * i..4 * i + 4)))
        .collect();
    for result in join_all(loads).await {
        assert_eq!(result.unwrap().entries_done, 4);
    }
    let segments = f.sink.segments.lock().unwrap().clone();
    let mut all: Vec<EntryId> = segments
        .iter()
        .flat_map(|s| s.entries.clone())
        .collect();
    all.sort();
    assert_eq!(all, idsDevice(0..24));
    for segment in &segments {
        check_contents(&f, &source, segment);
    }
    free_all(&f);
}
