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
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::slot_bytes::slot_bytes;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn pack_fills_slot_in_order_and_keeps_overflow_payload() {
    let ring = StagingRing::new(1, 64).unwrap();
    let slot = ring.acquire().unwrap();
    let vectors = Vectors::new(&[(0, 10), (1, 20), (2, 30)]);
    let all = items(&[0, 1, 2], &[]);
    let mut pending = None;
    let run = pack(&ring, slot, &all, &mut pending, &vectors, 16).unwrap();
    assert_eq!(run.entries, vec![idDevice(0), idDevice(1)]);
    assert_eq!(run.offsets, vec![0, 16]);
    assert_eq!(run.end, 36);
    assert_eq!(run.removed, 0);
    assert_eq!(run.done(), 2);
    assert_eq!(vectors.reads.get(), 3);
    assert_eq!(pending.as_ref().map(| p | p.len()), Some(30));
    let bytes = slot_bytes(&ring, slot);
    assert!(bytes[..10].iter().all(|& b | b == 1));
    assert!(bytes[10..16].iter().all(|& b | b == 0));
    assert!(bytes[16..36].iter().all(|& b | b == 2));
    ring.release(slot).unwrap();
    let slot = ring.acquire().unwrap();
    let run = pack(&ring, slot, &all[2..], &mut pending, &vectors, 16).unwrap();
    assert_eq!(run.entries, vec![idDevice(2)]);
    assert_eq!(run.offsets, vec![0]);
    assert_eq!(run.end, 30);
    assert_eq!(vectors.reads.get(), 3, "the kept payload is not read again");
    assert!(pending.is_none());
}
