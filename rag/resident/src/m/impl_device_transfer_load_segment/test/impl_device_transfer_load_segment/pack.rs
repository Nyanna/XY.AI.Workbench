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
use crate::l::impl_device_transfer_gather::b::pack_run::pack_run::pack_run;
use crate::l::impl_device_transfer_gather::b::write_slot::write_slot::write_slot;
use std::option::Option;
use std::result::Result;

pub(crate) fn pack(
    ring: &StagingRing,
    slot: SlotId,
    items: &[(EntryId, Option<Stamp>)],
    pending: &mut Option<SharedBytes>,
    vectors: &Vectors,
    align: u64,
) -> Result<PackedRun, PackError> {
    pack_run(
        items,
        pending,
        ring.slot_size() as u64,
        align,
        |entry| vectors.read(entry),
        |from, to, bytes| write_slot(ring, slot, from, to, bytes),
    )
}
