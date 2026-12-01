use crate::b::variable_repr::VariableRepr;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

/// Variable layout (offset table or sorted extents).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VariableLayout {
    pub(crate) repr: VariableRepr,
}
