use crate::a::entry_id::EntryId;
use crate::m::impl_inner_state_place::b::reserved_placement::ReservedPlacement;

/// Slot reserved for the kernel write of one entry; invisible to readers until committed.
pub(crate) struct KernelSlot {
    pub(crate) entry: EntryId,
    pub(crate) placement: ReservedPlacement,
}
