use crate::f::active_calibration::ActiveCalibration;
use crate::e::calibration_record::CalibrationRecord;
use crate::a::calibration_status::CalibrationStatus;
use crate::e::calibration_store::CalibrationStore;
use crate::a::fingerprint::Fingerprint;
use crate::b::persist_error::PersistError;
use crate::c::precision_profile::PrecisionProfile;
use crate::g::resource_calibration::ResourceCalibration;
use crate::f::filter_profiles::filter_profiles;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::Into;
use std::ops::FnOnce;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl ResourceCalibration {
    pub(crate) fn activate(
        &self,
        measure: impl FnOnce(&Fingerprint) -> Result<CalibrationRecord, String>,
    ) -> Result<&ActiveCalibration, String> {
        self.active
            .get_or_init(|| {
                let mut record = measure(&self.fingerprint)?;
                if record.fingerprint != self.fingerprint
                    || self.fingerprint.execution.is_empty()
                {
                    return Err(
                        "calibration returned a record for the wrong execution context"
                            .into(),
                    );
                }
                filter_profiles(&mut record, self.supports);
                if record.profiles.is_empty() {
                    return Err(
                        "calibration found no usable profile for the resource".into(),
                    );
                }
                CalibrationStore::save_at(&self.directory, &record)
                    .map_err(|error| {
                        format!(
                            "cannot persist calibration in {}: {error}", self.directory
                            .display()
                        )
                    })?;
                Ok(ActiveCalibration {
                    record,
                    status: CalibrationStatus::Measured,
                })
            })
            .as_ref()
            .map_err(Clone::clone)
    }
}
