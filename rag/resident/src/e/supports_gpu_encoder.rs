use crate::a::axis::AXIS;
use crate::a::name::Name;
use crate::c::precision_profile::PrecisionProfile;
use crate::d::supports_fp32_encoder::supports_fp32_encoder;
use std::cmp::PartialEq;
use std::iter::Iterator;

pub(crate) fn supports_gpu_encoder(profile: &PrecisionProfile) -> bool {
    supports_fp32_encoder(profile)
        || (profile.config.len() == 1
            && profile
                .config
                .iter()
                .any(|(axis, value)| axis.as_str() == AXIS && value.as_str() == "f16"))
}
