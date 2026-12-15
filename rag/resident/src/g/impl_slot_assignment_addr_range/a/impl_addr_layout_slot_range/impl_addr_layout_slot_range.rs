use crate::d::addr_layout::AddrLayout;
use crate::a::fixed_layout::FixedLayout;
use crate::a::slot_kernel::SlotKernel;
use crate::c::variable_layout::VariableLayout;
use std::ops::Range;
use std::option::Option;
use crate::d::addr_layout::AddrLayout::Fixed;
use crate::d::addr_layout::AddrLayout::Variable;

impl AddrLayout {
    /// Address range of a slot (fixed: full stride width; variable: `[start, start+len)`).
    pub(crate) fn slot_range(&self, slot: SlotKernel) -> Option<Range<u64>> {
        match self {
            Fixed(f) => f.slot_range(slot),
            Variable(v) => v.slot_range(slot),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_addr_layout_slot_range.rs"]
mod tests;
