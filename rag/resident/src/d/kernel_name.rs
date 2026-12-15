use crate::a::compensated::COMPENSATED;
use crate::a::fp32::FP32;
use crate::a::kernel::KERNEL;
use crate::a::name::Name;
use crate::c::precision_profile::PrecisionProfile;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option;

pub(crate) fn kernel_name(profile: &PrecisionProfile) -> Option<&'static str> {
    if profile.config.len() != 1 {
        return None;
    }
    let name = profile
        .config
        .iter()
        .find(|(axis, _)| axis.as_str() == KERNEL)?
        .1
        .as_str();
    [FP32, COMPENSATED].into_iter().find(|candidate| *candidate == name)
}
