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
fn pack_only_removed_entries_has_no_data() {
    let ring = StagingRing::new(1, 64).unwrap();
    let slot = ring.acquire().unwrap();
    let vectors = Vectors::new(&[]);
    let run = pack(&ring, slot, &items(&[4, 5], &[4, 5]), &mut None, &vectors, 16)
        .unwrap();
    assert!(run.entries.is_empty());
    assert_eq!(run.removed, 2);
    assert_eq!(run.end, 0);
    assert_eq!(run.done(), 2);
    assert_eq!(vectors.reads.get(), 0);
}
