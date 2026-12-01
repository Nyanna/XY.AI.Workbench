use crate::a::addr::Addr;
use crate::d::addr_layout::AddrLayout;
use crate::a::fixed_layout::FixedLayout;
use crate::a::slot_kernel::SlotKernel;
use crate::c::variable_layout::VariableLayout;
use std::option::Option;

impl AddrLayout {
    /// Address to slot; `None` when the address lies in no slot.
    pub(crate) fn slot_of(&self, addr: Addr) -> Option<SlotKernel> {
        match self {
            AddrLayout::Fixed(f) => f.slot_of(addr.0),
            AddrLayout::Variable(v) => v.slot_of(addr.0),
        }
    }
}
