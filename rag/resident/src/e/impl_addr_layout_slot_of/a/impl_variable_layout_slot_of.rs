use crate::a::slot_kernel::SlotKernel;
use crate::c::variable_layout::VariableLayout;
use crate::b::variable_repr::VariableRepr;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::b::variable_repr::VariableRepr::Extents;
use crate::b::variable_repr::VariableRepr::Offsets;

impl VariableLayout {
    pub(crate) fn slot_of(&self, addr: u64) -> Option<SlotKernel> {
        match &self.repr {
            Offsets(o) => {
                let n = o.len() - 1;
                if addr < o[0] || addr >= o[n] {
                    return None;
                }
                let p = o.partition_point(|&x| x <= addr);
                Some(SlotKernel((p - 1) as u32))
            }
            Extents { sorted, .. } => {
                let p = sorted.partition_point(|&(s, _, _)| s <= addr);
                let &(_, end, slot) = sorted.get(p.checked_sub(1)?)?;
                (addr < end).then_some(SlotKernel(slot))
            }
        }
    }
}
