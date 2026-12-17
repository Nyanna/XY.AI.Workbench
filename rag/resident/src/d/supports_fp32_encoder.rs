use crate::a::axis::AXIS;
use crate::a::name::Name;
use crate::c::precision_profile::PrecisionProfile;
use std::cmp::PartialEq;
use std::iter::Iterator;

pub(crate) fn supports_fp32_encoder(profile: &PrecisionProfile) -> bool {
    profile.config.len() == 1
        && profile
            .config
            .iter()
            .any(|(axis, value)| axis.as_str() == AXIS && value.as_str() == "f32")
}
