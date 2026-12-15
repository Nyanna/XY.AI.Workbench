use crate::f::active_calibration::ActiveCalibration;
use crate::a::fingerprint::Fingerprint;
use crate::c::precision_profile::PrecisionProfile;
use std::path::PathBuf;
use std::result::Result;
use std::string::String;
use std::sync::OnceLock;

pub(crate) struct ResourceCalibration {
    pub(crate) directory: PathBuf,
    pub(crate) fingerprint: Fingerprint,
    pub(crate) supports: fn(&PrecisionProfile) -> bool,
    pub(crate) active: OnceLock<Result<ActiveCalibration, String>>,
}
