use crate::e::calibration_record::CalibrationRecord;
use crate::a::calibration_status::CalibrationStatus;

pub(crate) struct ActiveCalibration {
    pub(crate) record: CalibrationRecord,
    pub(crate) status: CalibrationStatus,
}
