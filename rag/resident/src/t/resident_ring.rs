use crate::a::entry_id::EntryId;
use crate::a::lock::lock;
use crate::a::stamp::Stamp;
use crate::k::gpu_services::GpuServices;
use crate::m::gpu_manager::GpuManager;

/// An entry of the RAM index that has a slot in the VRAM mirror.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RingEntry {
    pub(crate) entry: EntryId,
    /// Global slot of the entry in the segment table.
    pub(crate) slot: u32,
    /// Stamp of the vector the slot holds.
    pub(crate) resident: Stamp,
    /// The RAM index holds a newer stamp than the slot.
    pub(crate) stale: bool,
}

/// The resident entries of the RAM index in id order and the number of entries that are not
/// resident.
pub(crate) struct ResidentRing {
    pub(crate) entries: Vec<RingEntry>,
    pub(crate) dropped: usize,
}

/// Slots of the entries of `stamps` (the RAM index) in the mirror of `gpu`; an entry the mirror
/// does not hold counts as dropped, an entry whose slot holds an older stamp is marked stale.
pub(crate) fn resident_ring(gpu: &GpuManager, stamps: &[(EntryId, Stamp)]) -> ResidentRing {
    let mut entries = Vec::with_capacity(stamps.len());
    let mut dropped = 0;
    for &(entry, current) in stamps {
        let resident = lock(gpu.inner.services.residency()).get(entry);
        match (gpu.global_slot_of(entry), resident) {
            (Some(slot), Some(resident)) => {
                entries.push(RingEntry {
                    entry,
                    slot,
                    resident: resident.stamp,
                    stale: resident.stamp != current,
                });
            }
            _ => dropped += 1,
        }
    }
    ResidentRing { entries, dropped }
}
