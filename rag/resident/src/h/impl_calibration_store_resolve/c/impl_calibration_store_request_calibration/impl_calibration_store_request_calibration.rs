use crate::d::background_pool::BackgroundPool;
use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::a::fingerprint::Fingerprint;
use crate::b::in_flight_guard::InFlightGuard;
use crate::d::job_future::JobFuture;
use crate::b::persist_error::PersistError;
use crate::a::pool_error::PoolError;
use crate::c::precision_profile::PrecisionProfile;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::calibrate_record::calibrate_record;
use crate::h::impl_calibration_store_resolve::b::load_file::load_file::load_file;
use crate::a::lock::lock;
use crate::a::record_path::record_path;
use crate::f::save_record::save_record::save_record;
use log::info;
use log::warn;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use crate::b::persist_error::PersistError::Pool;

impl CalibrationStore {
    pub(crate) fn request_calibration(
        &self,
        req: CalibrationRequest,
    ) -> Result<
        Option<JobFuture<Result<CalibrationRecord, PersistError>>>,
        PersistError,
    > {
        let key = (req.fingerprint.subengine.clone(), req.fingerprint.model_id.clone());
        if !lock(&self.in_flight).insert(key.clone()) {
            return Ok(None);
        }
        let guard = InFlightGuard {
            set: Arc::clone(&self.in_flight),
            key,
        };
        let dir = self.dir.clone();
        let submitted = self
            .pool
            .submit(move || {
                let _guard = guard;
                run_jobCalibration(&dir, &req)
            });
        match submitted {
            Ok(future) => Ok(Some(future)),
            Err(e) => Err(Pool(e.to_string())),
        }
    }
}

pub(crate) fn run_jobCalibration(
    dir: &Path,
    req: &CalibrationRequest,
) -> Result<CalibrationRecord, PersistError> {
    let fp = &req.fingerprint;
    let outcome = calibrate_record(req)
        .and_then(|record| {
            let old = load_file(&record_path(dir, &fp.subengine, &fp.model_id))
                .ok()
                .map(|r| r.fingerprint);
            save_record(dir, &record)?;
            Ok((record, old))
        });
    match outcome {
        Ok((record, old)) => {
            info!(
                "calibration replaced subengine={} model_id={} profiles={} new={:?} old={:?}",
                fp.subengine, fp.model_id, record.profiles.len(), record.fingerprint, old
            );
            Ok(record)
        }
        Err(e) => {
            warn!(
                "recalibration failed subengine={} model_id={}: {e}", fp.subengine, fp
                .model_id
            );
            Err(e)
        }
    }
}
