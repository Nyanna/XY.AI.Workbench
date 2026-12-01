use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::collections::BTreeMap;
use std::iter::Iterator;

pub(crate) fn cfgCalibration(pairs: &[(&str, &str)]) -> BTreeMap<AxisCapability, ValueCapability> {
    pairs.iter().map(|(a, v)| (Name::new(a), Name::new(v))).collect()
}
