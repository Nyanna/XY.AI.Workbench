use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CapabilityError {
    EmptyValueSet { axis: AxisCapability },
}
