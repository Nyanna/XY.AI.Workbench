use std::path::PathBuf;
use std::sync::OnceLock;
use crate::a::fingerprint::Fingerprint;
use crate::b::persist_error::PersistError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::precision_profile::PrecisionProfile;
use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::b::persist_error::PersistError::NotFound;
use log::warn;
use std::collections::HashSet;
use std::iter::once;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CalibrationStatus {
    Cached,
    StaleModel,
    Measured,
}
pub(crate) struct ActiveCalibration {
    pub(crate) record: CalibrationRecord,
    pub(crate) status: CalibrationStatus,
}
pub(crate) struct ResourceCalibration {
    directory: PathBuf,
    fingerprint: Fingerprint,
    supports: fn(&PrecisionProfile) -> bool,
    active: OnceLock<Result<ActiveCalibration, String>>,
}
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
                        CalibrationStatus::Cached
                    } else {
                        CalibrationStatus::StaleModel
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
    pub(crate) fn ready(&self) -> Result<&ActiveCalibration, String> {
        self.active
            .get()
            .ok_or_else(|| "the resource has not been calibrated".to_string())?
            .as_ref()
            .map_err(Clone::clone)
    }
}
fn filter_profiles(
    record: &mut CalibrationRecord,
    supports: fn(&PrecisionProfile) -> bool,
) {
    let mut seen = HashSet::new();
    record
        .profiles
        .retain(|profile| supports(profile) && seen.insert(profile.config.clone()));
}
pub(crate) fn model_revision(model: &ModelDescriptor) -> Result<String, String> {
    model
        .weight_paths
        .iter()
        .chain(once(&model.config_path))
        .map(|path| {
            let meta = path
                .metadata()
                .map_err(|error| format!("{}: {error}", path.display()))?;
            Ok(format!("{}:{}:{:?}", path.display(), meta.len(), meta.modified().ok()))
        })
        .collect::<Result<Vec<_>, String>>()
        .map(|files| files.join(";"))
}
#[cfg(test)]
#[path = "test/resource_calibration.rs"]
mod tests;
