use crate::d::annotated::Annotated;
use crate::e::calibration_record::CalibrationRecord;
use crate::f::calibration_report::CalibrationReport;
use crate::c::combination::Combination;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::default_merge_threshold::DEFAULT_MERGE_THRESHOLD;
use crate::a::discard_reason::DiscardReason;
use crate::a::fingerprint::Fingerprint;
use crate::d::front_point::FrontPoint;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::measurement::Measurement;
use crate::a::name::Name;
use crate::b::outcome::Outcome;
use crate::b::persist_error::PersistError;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_error::ProfileError;
use crate::d::report_entry::ReportEntry;
use crate::a::stage_calibration::StageCalibration;
use crate::e::summary_calibration::SummaryCalibration;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::derive_profiles::derive_profiles;
use std::clone::Clone;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
use crate::a::discard_reason::DiscardReason::ExceedsMax;
use crate::a::discard_reason::DiscardReason::Failed;
use crate::a::discard_reason::DiscardReason::NonFinite;
use crate::a::discard_reason::DiscardReason::Other;
use crate::b::outcome::Outcome::Discarded;
use crate::b::outcome::Outcome::Dominated;
use crate::b::outcome::Outcome::Measured;
use crate::b::persist_error::PersistError::NoProfiles;

pub(crate) fn record_from_report(
    fp: Fingerprint,
    report: &CalibrationReport,
) -> Result<CalibrationRecord, PersistError> {
    let measurements: Vec<Measurement> = report
        .summary
        .front
        .iter()
        .map(|p| Measurement {
            config: p.combination.values().clone(),
            time: p.time.as_secs_f64(),
            deviation: p.deviation,
        })
        .collect();
    let profiles = match derive_profiles(&measurements, DEFAULT_MERGE_THRESHOLD) {
        Ok(p) if !p.is_empty() => p,
        _ => return Err(NoProfiles),
    };
    let mut unstable = false;
    let mut discarded = Vec::new();
    let mut pruned = Vec::new();
    for entry in &report.entries {
        match &entry.outcome {
            Measured {
                stable: false,
                ..
            } if matches!(entry.stage, StageCalibration::Verification | StageCalibration::Full) => {
                unstable = true;
            }
            Discarded(reason) => {
                discarded
                    .push(Annotated {
                        combination: entry.combination.clone(),
                        reason: discard_text(reason),
                    })
            }
            Dominated => {
                pruned
                    .push(Annotated {
                        combination: entry.combination.clone(),
                        reason: "dominated".to_string(),
                    })
            }
            _ => {}
        }
    }
    Ok(CalibrationRecord {
        fingerprint: fp,
        profiles,
        unstable,
        discarded,
        pruned,
    })
}

pub(crate) fn discard_text(reason: &DiscardReason) -> String {
    match reason {
        Failed(m) => format!("failed: {m}"),
        NonFinite => "non-finite deviation".to_string(),
        ExceedsMax => "exceeds max deviation".to_string(),
        Other(m) => m.clone(),
    }
}
