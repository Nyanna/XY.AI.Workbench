use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::collections::BTreeMap;
use std::default::Default;
use std::vec::Vec;

/// One value per axis, plus the sequence lengths of the test set.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct Combination {
    pub(crate) values: BTreeMap<AxisCapability, ValueCapability>,
    pub(crate) seq_lens: Vec<usize>,
}
