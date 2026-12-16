use crate::b::variable_repr::VariableRepr::Extents;
use crate::b::variable_repr::VariableRepr::Offsets;
use crate::c::variable_layout::VariableLayout;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl VariableLayout {
    /// The n+1 absolute offsets, only for `from_lengths`.
    pub(crate) fn offsets(&self) -> Option<&[u64]> {
        match &self.repr {
            Offsets(o) => Some(o),
            Extents { .. } => None,
        }
    }
}
