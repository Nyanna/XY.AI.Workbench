use crate::a::name::Name;
use crate::c::precision_profile::PrecisionProfile;
use std::collections::BTreeMap;

pub(crate) fn prof(position: f64) -> PrecisionProfile {
    PrecisionProfile {
        position,
        config: BTreeMap::new(),
    }
}
