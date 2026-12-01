use crate::a::entry_id::EntryId;
use crate::l::impl_device_transfer_gather::a::pack_error::PackError;
use crate::l::impl_device_transfer_gather::a::packed_run::PackedRun;
use crate::a::shared_bytes::SharedBytes;
use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::vectors::Vectors;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::id_device::idDevice;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::items::items;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::pack::pack;
use std::ops::Index;
use std::option::Option::None;

#[test]
fn pack_removed_entry_behind_overflow_is_left_for_next_run() {
    let ring = StagingRing::new(1, 32).unwrap();
    let slot = ring.acquire().unwrap();
    let vectors = Vectors::new(&[(0, 20), (1, 20), (3, 4)]);
    let all = items(&[0, 1, 2, 3], &[2]);
    let mut pending = None;
    let run = pack(&ring, slot, &all, &mut pending, &vectors, 16).unwrap();
    assert_eq!((run.entries.len(), run.removed, run.done()), (1, 0, 1));
    ring.release(slot).unwrap();
    let slot = ring.acquire().unwrap();
    let run = pack(&ring, slot, &all[1..], &mut pending, &vectors, 16).unwrap();
    assert_eq!(run.entries, vec![idDevice(1)]);
    assert_eq!(run.removed, 1);
    assert_eq!(run.done(), 2);
    ring.release(slot).unwrap();
    let slot = ring.acquire().unwrap();
    let run = pack(&ring, slot, &all[3..], &mut pending, &vectors, 16).unwrap();
    assert_eq!(run.entries, vec![idDevice(3)]);
    assert_eq!(run.removed, 0);
}
