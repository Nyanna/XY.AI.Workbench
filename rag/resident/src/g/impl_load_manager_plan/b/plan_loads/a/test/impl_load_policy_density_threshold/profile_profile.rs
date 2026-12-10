use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::b::value_capability::ValueCapability;
use std::collections::BTreeMap;
use std::iter::Iterator;

pub(crate) fn profileProfile(
    entries: &[(AxisCapability, ValueCapability)],
) -> PrecisionProfile {
    PrecisionProfile {
        position: Precision::new(128),
        config: entries.iter().cloned().collect::<BTreeMap<_, _>>(),
    }
}
