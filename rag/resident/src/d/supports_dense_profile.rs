use crate::a::name::Name;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::resource::RESOURCE;
use std::cmp::PartialEq;
use std::iter::Iterator;

pub(crate) fn supports_dense_profile(profile: &PrecisionProfile) -> bool {
    profile.config.len() == 1
        && profile
            .config
            .iter()
            .any(|(axis, value)| {
                axis.as_str() == "kernel" && value.as_str() == RESOURCE
            })
}
