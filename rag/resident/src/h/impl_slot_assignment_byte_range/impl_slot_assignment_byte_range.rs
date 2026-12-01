use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use std::ops::Range;
use std::result::Result;

impl SlotAssignment {
    /// Absolute byte range in the arena offset space.
    pub(crate) fn byte_range(&self, slot: SlotKernel) -> Result<Range<u64>, SlotError> {
        let r = self.addr_range(slot)?;
        self.to_arena_range(r)
    }
}
