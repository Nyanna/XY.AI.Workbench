use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::b::derive_profiles::a::normalize_pareto::normalizePareto;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::vec::Vec;

pub(crate) fn positions(points: &[(f64, f64)], log_time: bool) -> Vec<f64> {
    let n = points.len();
    match n {
        0 => return Vec::new(),
        1 => return vec![0.5],
        _ => {}
    }
    let times: Vec<f64> = points
        .iter()
        .map(|p| {
            if log_time {
                p.0.max(f64::MIN_POSITIVE).ln()
            } else {
                p.0
            }
        })
        .collect();
    let devs: Vec<f64> = points.iter().map(|p| p.1).collect();
    let xs = normalizePareto(&times);
    let ys = normalizePareto(&devs);

    let mut cumulative = Vec::with_capacity(n);
    let mut total = 0.0_f64;
    cumulative.push(0.0);
    for i in 1..n {
        total += (xs[i] - xs[i - 1]).hypot(ys[i] - ys[i - 1]);
        cumulative.push(total);
    }
    if !(total > 0.0) || !total.is_finite() {
        let denom = (n - 1) as f64;
        return (0..n).map(|i| i as f64 / denom).collect();
    }
    let mut out: Vec<f64> = cumulative
        .into_iter()
        .map(|c| (c / total).clamp(0.0, 1.0))
        .collect();
    out[n - 1] = 1.0;
    out
}

#[cfg(test)]
#[path = "test/positions.rs"]
mod tests;
