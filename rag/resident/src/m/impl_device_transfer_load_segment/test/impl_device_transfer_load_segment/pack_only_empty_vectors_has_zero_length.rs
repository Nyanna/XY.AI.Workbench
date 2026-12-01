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
use std::option::Option::None;

#[test]
fn pack_only_empty_vectors_has_zero_length() {
    let ring = StagingRing::new(1, 64).unwrap();
    let slot = ring.acquire().unwrap();
    let vectors = Vectors::new(&[(0, 0), (1, 0)]);
    let run = pack(&ring, slot, &items(&[0, 1], &[]), &mut None, &vectors, 16).unwrap();
    assert_eq!(run.entries.len(), 2);
    assert_eq!(run.end, 0);
    assert_eq!(run.done(), 2);
}
