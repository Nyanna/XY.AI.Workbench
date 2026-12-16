use crate::d::addr_layout::AddrLayout;
use crate::a::fixed_layout::FixedLayout;
use crate::c::variable_layout::VariableLayout;

impl AddrLayout {
    pub(crate) fn len(&self) -> usize {
        match self {
            AddrLayout::Fixed(f) => f.count as usize,
            AddrLayout::Variable(v) => v.len(),
        }
    }
}
