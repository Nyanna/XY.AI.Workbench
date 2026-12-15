use crate::a::addr::Addr;
use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::c::bindings::Bindings;
use crate::b::region_handle::RegionHandle;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::c::variable_layout::VariableLayout;
use std::default::Default;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::RwLock;
use crate::a::addr_layout_error::AddrLayoutError::Overflow;
use crate::c::slot_error::SlotError::RegionTooSmall;
use crate::d::addr_layout::AddrLayout::Variable;

impl SlotAssignment {
    /// Slot `i` has `lengths[i]` bytes, contiguous from the region start.
    pub(crate) fn variable(
        region: RegionHandle,
        device_base: Addr,
        lengths: &[u64],
    ) -> Result<SlotAssignment, SlotError> {
        let layout = VariableLayout::from_lengths(device_base.0, lengths)?;
        let needed = lengths
            .iter()
            .try_fold(0u64, |acc, &l| acc.checked_add(l))
            .ok_or(SlotError::Addr(Overflow))?;
        if needed > region.len() {
            return Err(RegionTooSmall {
                needed,
                available: region.len(),
            });
        }
        Ok(SlotAssignment {
            bindings: RwLock::new(Bindings::default()),
            layout: Variable(layout),
            region,
            device_base,
            slot_count: lengths.len() as u32,
        })
    }
}
