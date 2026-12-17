use crate::f::active_calibration::ActiveCalibration;
use crate::e::calibration_record::CalibrationRecord;
use crate::a::calibration_status::CalibrationStatus;
use crate::a::d_type_d::DTypeD;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::g::resource_calibration::ResourceCalibration;
use crate::a::selection_error::SelectionError;
use crate::d::supports_fp32_encoder::supports_fp32_encoder;
use crate::e::supports_gpu_encoder::supports_gpu_encoder;
use crate::a::d_type_d::DTypeD::F16;
use crate::a::d_type_d::DTypeD::F32;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl EncoderProfiles {
    pub(crate) fn select(
        &self,
        wish: Precision,
    ) -> Result<(DTypeD, Precision, CalibrationStatus, usize), String> {
        let active = self.cache.ready()?;
        let profiles = &active.record.profiles;
        let profile = self
            .selector
            .select(wish, profiles)
            .map_err(|e| format!("encoder profile: {e:?}"))?;
        let dtype = if supports_fp32_encoder(profile) {
            F32
        } else if self.fp16 && supports_gpu_encoder(profile) {
            F16
        } else {
            return Err("the measured encoder configuration is not registered".into());
        };
        Ok((dtype, profile.position, active.status, profiles.len()))
    }
}

#[cfg(test)]
#[path = "test/impl_encoder_profiles_select.rs"]
mod tests;
