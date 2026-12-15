use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::measurement::Measurement;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_error::ProfileError;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::a::normalize_pareto::normalizePareto;
use crate::a::pareto_front::pareto_front;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::b::positions::positions;
use log::info;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::profile_error::ProfileError::InvalidThreshold;

pub(crate) fn derive_profiles(
    measurements: &[Measurement],
    merge_threshold: f64,
) -> Result<Vec<PrecisionProfile>, ProfileError> {
    if !merge_threshold.is_finite() || merge_threshold < 0.0 {
        return Err(InvalidThreshold(merge_threshold));
    }
    let usable: Vec<Measurement> = measurements
        .iter()
        .filter(|m| m.time.is_finite() && m.deviation.is_finite() && m.time > 0.0)
        .cloned()
        .collect();
    let front = pareto_front(&usable, |m| (m.time, m.deviation));
    if front.is_empty() {
        return Ok(Vec::new());
    }
    let log_times: Vec<f64> = front.iter().map(|m| m.time.ln()).collect();
    let t_hat = normalizePareto(&log_times);
    let last = front.len() - 1;
    let mut remaining: Vec<&Measurement> = Vec::with_capacity(front.len());
    for (i, m) in front.iter().enumerate() {
        let removed = i < last && t_hat[i + 1] - t_hat[i] < merge_threshold;
        if removed {
            info!(
                "profile filter removed config={:?} time={} deviation={}", m.config, m
                .time, m.deviation
            );
        } else {
            remaining.push(m);
        }
    }
    if remaining.is_empty() {
        return Ok(Vec::new());
    }
    let pairs: Vec<(f64, f64)> = remaining
        .iter()
        .map(|m| (m.time, m.deviation))
        .collect();
    let pos = positions(&pairs, true);
    let mut representatives: Vec<&Measurement> = Vec::new();
    let mut group_best = 0usize;
    for k in 1..=remaining.len() {
        let boundary = k == remaining.len() || pos[k] - pos[k - 1] >= merge_threshold;
        if boundary {
            representatives.push(remaining[group_best]);
            if k < remaining.len() {
                group_best = k;
            }
        } else if remaining[k].deviation < remaining[group_best].deviation {
            group_best = k;
        }
    }
    let rep_pairs: Vec<(f64, f64)> = representatives
        .iter()
        .map(|m| (m.time, m.deviation))
        .collect();
    let rep_pos = positions(&rep_pairs, true);
    Ok(
        representatives
            .into_iter()
            .zip(rep_pos)
            .filter_map(|(m, position)| {
                Some(PrecisionProfile {
                    position: Precision::from_fraction(position)?,
                    config: m.config.clone(),
                })
            })
            .collect(),
    )
}

#[cfg(test)]
#[path = "test/derive_profiles.rs"]
mod tests;
