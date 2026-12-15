use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use std::collections::BTreeMap;

pub(crate) fn prof(level: u8) -> PrecisionProfile {
    PrecisionProfile {
        position: Precision::new(level),
        config: BTreeMap::new(),
    }
}
