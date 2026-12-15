use crate::d::annotated::Annotated;
use crate::e::calibration_record::CalibrationRecord;
use crate::a::fingerprint::Fingerprint;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use std::clone::Clone;
use std::default::Default;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

pub(crate) fn measured(fp: &Fingerprint) -> Result<CalibrationRecord, String> {
    Ok(CalibrationRecord {
        fingerprint: fp.clone(),
        profiles: vec![PrecisionProfile { position: Precision::new(128), config: Default::default() }],
        unstable: false,
        discarded: Vec::new(),
        pruned: Vec::new(),
    })
}
