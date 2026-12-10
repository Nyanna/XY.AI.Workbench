use crate::a::entry_id::EntryId;
use crate::g::reserved_placement::ReservedPlacement;

/// Slot reserved for the kernel write of one entry; invisible to readers until committed.
pub(crate) struct KernelSlot {
    pub(crate) entry: EntryId,
    pub(crate) placement: ReservedPlacement,
}
