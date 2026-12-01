use crate::a::fixed_layout::FixedLayout;
use crate::c::variable_layout::VariableLayout;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AddrLayout {
    Fixed(FixedLayout),
    Variable(VariableLayout),
}
