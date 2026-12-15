use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::b::value_capability::ValueCapability;
use crate::c::operands::operands;
use std::collections::BTreeMap;
use std::convert::From;

pub(crate) fn profileScoring(position: u8, operands_value: ValueCapability) -> PrecisionProfile {
    let config: BTreeMap<AxisCapability, ValueCapability> =
        BTreeMap::from([(operands(), operands_value)]);
    PrecisionProfile { position: Precision::new(position), config }
}
