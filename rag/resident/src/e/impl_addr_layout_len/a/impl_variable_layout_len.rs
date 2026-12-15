use crate::a::extent::Extent;
use crate::c::variable_layout::VariableLayout;
use crate::b::variable_repr::VariableRepr;

impl VariableLayout {
    pub(crate) fn len(&self) -> usize {
        match &self.repr {
            Offsets(o) => o.len() - 1,
            Extents { by_slot, .. } => by_slot.len(),
        }
    }
}
