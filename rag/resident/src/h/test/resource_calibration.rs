use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::a::precision::Precision;

fn cache_dir() -> PathBuf {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    std::env::temp_dir().join(format!("resident-calibration-{}-{now}", std::process::id()))
}

fn fingerprint() -> Fingerprint {
    Fingerprint {
        model_id: "model".into(),
        subengine: "cpu".into(),
        execution: "similarity-v1".into(),
        model_revision: "original".into(),
        ..Fingerprint::default()
    }
}

fn measured(fp: &Fingerprint) -> Result<CalibrationRecord, String> {
    Ok(CalibrationRecord {
        fingerprint: fp.clone(),
        profiles: vec![PrecisionProfile { position: Precision::new(128), config: Default::default() }],
        unstable: false,
        discarded: Vec::new(),
        pruned: Vec::new(),
    })
}

#[test]
fn activates_once_and_reopens_without_measuring() {
    let dir = cache_dir();
    let fp = fingerprint();
    let state = ResourceCalibration::new(dir.clone(), fp.clone(), false, |_| true);
    assert!(state.ready().is_err());
    assert!(!dir.exists());
    assert_eq!(state.activate(measured).unwrap().status, CalibrationStatus::Measured);
    assert!(state.activate(|_| panic!("measured twice")).is_ok());

    let reopened = ResourceCalibration::new(dir.clone(), fp, false, |_| true);
    assert_eq!(reopened.activate(|_| panic!("valid cache was not reused")).unwrap().status,
        CalibrationStatus::Cached);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn distinguishes_compatible_model_change_from_execution_change() {
    let dir = cache_dir();
    let mut fp = fingerprint();
    CalibrationStore::save_at(&dir, &measured(&fp).unwrap()).unwrap();
    fp.model_revision = "updated".into();
    let stale = ResourceCalibration::new(dir.clone(), fp.clone(), true, |_| true);
    assert_eq!(stale.ready().unwrap().status, CalibrationStatus::StaleModel);
    fp.execution = "similarity-v2".into();
    let incompatible = ResourceCalibration::new(dir.clone(), fp, true, |_| true);
    assert!(incompatible.ready().is_err());
    assert_eq!(incompatible.activate(measured).unwrap().status, CalibrationStatus::Measured);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rejects_unsupported_cached_and_measured_records() {
    let dir = cache_dir();
    let fp = fingerprint();
    CalibrationStore::save_at(&dir, &measured(&fp).unwrap()).unwrap();
    let unsupported = ResourceCalibration::new(dir.clone(), fp, false, |_| false);
    assert!(unsupported.ready().is_err());
    assert!(unsupported.activate(measured).is_err());
    assert!(unsupported.activate(|_| panic!("failed activation was retried")).is_err());
    fs::remove_dir_all(dir).unwrap();
}
