use crate::c::variable_layout::VariableLayout;
use crate::b::variable_repr::VariableRepr;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::b::variable_repr::VariableRepr::Extents;
use crate::b::variable_repr::VariableRepr::Offsets;

impl VariableLayout {
    /// The n+1 absolute offsets, only for `from_lengths`.
    pub(crate) fn offsets(&self) -> Option<&[u64]> {
        match &self.repr {
            Offsets(o) => Some(o),
            Extents { .. } => None,
        }
    }
}
