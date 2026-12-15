use crate::d::addr_layout::AddrLayout;
use crate::a::fixed_layout::FixedLayout;
use crate::c::variable_layout::VariableLayout;
use crate::d::addr_layout::AddrLayout::Fixed;
use crate::d::addr_layout::AddrLayout::Variable;

impl AddrLayout {
    pub(crate) fn len(&self) -> usize {
        match self {
            Fixed(f) => f.count as usize,
            Variable(v) => v.len(),
        }
    }
}
