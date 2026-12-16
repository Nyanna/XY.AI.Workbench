use std::collections::HashSet;
use crate::e::calibration_record::CalibrationRecord;
use crate::a::name::Name;
use crate::c::precision_profile::PrecisionProfile;
use std::clone::Clone;

pub(crate) fn filter_profiles(
    record: &mut CalibrationRecord,
    supports: fn(&PrecisionProfile) -> bool,
) {
    let mut seen = HashSet::new();
    record
        .profiles
        .retain(|profile| supports(profile) && seen.insert(profile.config.clone()));
}
