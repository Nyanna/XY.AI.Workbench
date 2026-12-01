use crate::e::calibration_record::CalibrationRecord;
use crate::d::job_future::JobFuture;
use crate::h::impl_calibration_store_resolve::a::missing_resolution::MissingResolution;
use crate::b::persist_error::PersistError;
use std::option::Option;
use std::result::Result;

pub(crate) enum ResolutionCalibration {
    Calibrated { record: CalibrationRecord },
    Stale {
        record: CalibrationRecord,
        /// `None` if a recalibration for the same key is already running or submit failed.
        recalibration: Option<JobFuture<Result<CalibrationRecord, PersistError>>>,
    },
    Missing(MissingResolution),
}
