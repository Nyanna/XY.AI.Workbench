use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::default::Default;

/// Map from axis to a non-empty set of values; also used as requirements.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub(crate) struct CapabilitySet(pub(crate) BTreeMap<AxisCapability, BTreeSet<ValueCapability>>);

#[cfg(test)]
#[path = "test/capability_set.rs"]
mod tests;
