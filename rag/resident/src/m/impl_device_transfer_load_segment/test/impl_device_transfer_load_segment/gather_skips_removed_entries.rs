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
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;

#[test]
fn gather_skips_removed_entries() {
    let mut vectors: Vec<Option<Vec<u8>>> = (0..8)
        .map(|i| Some(vec![i as u8 + 1; 32]))
        .collect();
    vectors[3] = None;
    let source = MemSource::new(vectors, false);
    let Some(f) = fixtureDevice(source.clone(), 2, 64) else { return };
    let report = f.transfer.load_segment_blocking(&idsDevice(0..8)).unwrap();
    assert_eq!(report.entries_done, 8);
    assert_eq!(report.bytes, 7 * 32);
    let segments = f.sink.segments.lock().unwrap().clone();
    let all: Vec<EntryId> = segments.iter().flat_map(|s| s.entries.clone()).collect();
    assert_eq!(all, vec![idDevice(0), idDevice(1), idDevice(2), idDevice(4), idDevice(5), idDevice(6), idDevice(7)]);
    for segment in &segments {
        assert_eq!(segment.bindings.len(), segment.entries.len());
        check_contents(&f, &source, segment);
    }
    free_all(&f);
}
