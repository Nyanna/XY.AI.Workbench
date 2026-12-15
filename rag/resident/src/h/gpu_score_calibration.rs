use crate::e::calibration_record::CalibrationRecord;
use crate::a::fingerprint::Fingerprint;
use crate::g::resource_calibration::ResourceCalibration;
use std::boxed::Box;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::result::Result;
use std::string::String;

pub(crate) struct GpuScoreCalibration {
    pub(crate) cache: ResourceCalibration,
    pub(crate) measure: Box<
        dyn Fn(&Fingerprint) -> Result<CalibrationRecord, String> + Send + Sync,
    >,
}
