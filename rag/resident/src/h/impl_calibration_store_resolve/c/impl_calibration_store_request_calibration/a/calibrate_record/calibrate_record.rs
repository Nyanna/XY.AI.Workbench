use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::e::calibration_record::CalibrationRecord;
use crate::f::calibration_report::CalibrationReport;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::c::capability_set::CapabilitySet;
use crate::a::fingerprint::Fingerprint;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::persist_error::PersistError;
use crate::a::target_calibration::TargetCalibration;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::record_from_report::record_from_report;
use crate::g::run_calibration::run_calibration::run_calibration;
use std::clone::Clone;
use std::ops::Deref;
use std::result::Result;
use crate::b::persist_error::PersistError::Calibration;

pub(crate) fn calibrate_record(
    req: &CalibrationRequest,
) -> Result<CalibrationRecord, PersistError> {
    let target = TargetCalibration {
        subengine: req.fingerprint.subengine.clone(),
        model_id: req.fingerprint.model_id.clone(),
    };
    let report = run_calibration(
            target,
            &req.capabilities,
            &req.model,
            &*req.backend,
            &req.config,
        )
        .map_err(Calibration)?;
    record_from_report(req.fingerprint.clone(), &report)
}
