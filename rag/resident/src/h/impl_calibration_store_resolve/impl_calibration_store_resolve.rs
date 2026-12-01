use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::a::fingerprint::Fingerprint;
use crate::d::job_future::JobFuture;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy;
use crate::h::impl_calibration_store_resolve::a::missing_resolution::MissingResolution;
use crate::b::persist_error::PersistError;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration;
use crate::h::impl_calibration_store_resolve::b::most_precise_combination::most_precise_combination;
use log::warn;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;

impl CalibrationStore {
    pub(crate) fn resolve(
        &self,
        req: &CalibrationRequest,
        policy: MissingPolicy,
    ) -> ResolutionCalibration {
        let fp = &req.fingerprint;
        match self.load(&fp.subengine, &fp.model_id) {
            Ok(record) if record.fingerprint == *fp => ResolutionCalibration::Calibrated { record },
            Ok(record) => {
                let recalibration = match self.request_calibration(req.clone()) {
                    Ok(future) => future,
                    Err(e) => {
                        log::warn!(
                            "recalibration not started subengine={} model_id={}: {e}", fp
                            .subengine, fp.model_id
                        );
                        None
                    }
                };
                ResolutionCalibration::Stale {
                    record,
                    recalibration,
                }
            }
            Err(e) => {
                if let PersistError::Unreadable(m) = &e {
                    log::warn!(
                        "calibration file unreadable subengine={} model_id={}: {m}", fp
                        .subengine, fp.model_id
                    );
                }
                match policy {
                    MissingPolicy::ExplicitCalibrate => {
                        ResolutionCalibration::Missing(MissingResolution::CalibrateCommand)
                    }
                    MissingPolicy::MostPreciseValid => {
                        log::warn!(
                            "no calibration subengine={} model_id={}; using most precise combination",
                            fp.subengine, fp.model_id
                        );
                        ResolutionCalibration::Missing(
                            MissingResolution::Fallback(
                                most_precise_combination(&req.capabilities),
                            ),
                        )
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "test/impl_calibration_store_resolve.rs"]
mod tests;
