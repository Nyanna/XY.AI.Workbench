use crate::a::extent::Extent;
use crate::a::slot_kernel::SlotKernel;
use crate::c::variable_layout::VariableLayout;
use crate::b::variable_repr::VariableRepr;
use std::ops::Index;
use std::ops::Range;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::b::variable_repr::VariableRepr::Extents;
use crate::b::variable_repr::VariableRepr::Offsets;

impl VariableLayout {
    pub(crate) fn slot_range(&self, slot: SlotKernel) -> Option<Range<u64>> {
        let i = slot.0 as usize;
        match &self.repr {
            Offsets(o) => {
                if i + 1 >= o.len() {
                    return None;
                }
                Some(o[i]..o[i + 1])
            }
            Extents { by_slot, .. } => {
                let e = by_slot.get(i)?;
                Some(e.start..e.start + e.len)
            }
        }
    }
}
