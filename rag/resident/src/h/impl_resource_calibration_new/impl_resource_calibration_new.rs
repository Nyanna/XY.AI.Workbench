use crate::f::active_calibration::ActiveCalibration;
use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::a::fingerprint::Fingerprint;
use crate::c::precision_profile::PrecisionProfile;
use crate::g::resource_calibration::ResourceCalibration;
use crate::f::filter_profiles::filter_profiles;
use crate::a::calibration_status::CalibrationStatus::Cached;
use crate::a::calibration_status::CalibrationStatus::StaleModel;
use crate::b::persist_error::PersistError::NotFound;
use log::warn;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::path::PathBuf;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::OnceLock;

impl ResourceCalibration {
    pub(crate) fn new(
        directory: PathBuf,
        fingerprint: Fingerprint,
        model_independent: bool,
        supports: fn(&PrecisionProfile) -> bool,
    ) -> Self {
        let active = OnceLock::new();
        match CalibrationStore::load_at(&directory, &fingerprint) {
            Ok(mut record) => {
                let mut expected = fingerprint.clone();
                if model_independent {
                    expected
                        .model_revision
                        .clone_from(&record.fingerprint.model_revision);
                }
                if record.fingerprint == expected && !fingerprint.execution.is_empty() {
                    let status = if record.fingerprint == fingerprint {
                        Cached
                    } else {
                        StaleModel
                    };
                    filter_profiles(&mut record, supports);
                    if !record.profiles.is_empty() {
                        let _ = active
                            .set(
                                Ok(ActiveCalibration {
                                    record,
                                    status,
                                }),
                            );
                    }
                }
            }
            Err(NotFound) => {}
            Err(error) => {
                warn!(
                    "{} calibration cannot be read: {error}", fingerprint.subengine
                )
            }
        }
        Self {
            directory,
            fingerprint,
            supports,
            active,
        }
    }
}
