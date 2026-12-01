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
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::items::items;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::pack::pack;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::slot_bytes::slot_bytes;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;

#[test]
fn pack_zero_fills_padding_of_reused_slot() {
    let ring = StagingRing::new(1, 64).unwrap();
    let slot = ring.acquire().unwrap();
    ring.with_payload(slot, |p| p.fill(0xFF)).unwrap();
    let vectors = Vectors::new(&[(0, 5), (1, 5)]);
    let run = pack(&ring, slot, &items(&[0, 1], &[]), &mut None, &vectors, 16).unwrap();
    assert_eq!(run.offsets, vec![0, 16]);
    let bytes = slot_bytes(&ring, slot);
    assert!(bytes[5..16].iter().all(|& b | b == 0));
    assert!(bytes[21..].iter().all(|& b | b == 0xFF));
}
