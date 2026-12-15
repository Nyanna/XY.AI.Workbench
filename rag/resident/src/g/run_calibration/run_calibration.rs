use crate::b::axis_capability::AxisCapability;
use crate::a::budget_status::BudgetStatus;
use crate::d::calibration_backend::CalibrationBackend;
use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::f::calibration_report::CalibrationReport;
use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::counters::Counters;
use crate::a::discard_reason::DiscardReason;
use crate::d::front_point::FrontPoint;
use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::name::Name;
use crate::b::outcome::Outcome;
use crate::d::report_entry::ReportEntry;
use crate::g::run_calibration::a::runner::Runner;
use crate::a::skip_reason::SkipReason;
use crate::a::stage_calibration::StageCalibration;
use crate::e::summary_calibration::SummaryCalibration;
use crate::a::target_calibration::TargetCalibration;
use crate::b::value_capability::ValueCapability;
use crate::d::check_name::check_name;
use crate::g::run_calibration::a::describe::describe::describe;
use crate::g::run_calibration::a::put_calibration::putCalibration;
use crate::g::run_calibration::a::sequence_lengths::sequence_lengths;
use crate::g::run_calibration::a::sort_values::sort_values;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::collections::HashSet;
use std::default::Default;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::time::Duration;
use std::time::Instant;
use std::vec::Vec;
use crate::a::calibration_error::CalibrationError::Capability;
use crate::a::calibration_error::CalibrationError::InvalidName;
use crate::a::calibration_error::CalibrationError::Model;
use crate::a::calibration_error::CalibrationError::TargetMismatch;
use crate::a::model_config_error::ModelConfigError::Incompatible;
use crate::a::stage_calibration::StageCalibration::Axis;
use crate::a::stage_calibration::StageCalibration::Full;
use crate::a::stage_calibration::StageCalibration::Verification;
use crate::b::outcome::Outcome::Discarded;
use crate::b::outcome::Outcome::Dominated;
use crate::b::outcome::Outcome::Measured;
use crate::b::outcome::Outcome::Skipped;
use std::iter::once;

pub(crate) fn run_calibration(
    target: TargetCalibration,
    capabilities: &CapabilitySet,
    model: &ModelDescriptor,
    backend: &dyn CalibrationBackend,
    config: &CalibrationConfig,
) -> Result<CalibrationReport, CalibrationError> {
    let start = Instant::now();
    let mut cfg = config.clone();
    cfg.min_repeats = cfg.min_repeats.max(3);
    if let Err(Incompatible { reason }) = model.validate() {
        return Err(Model(reason));
    }
    if target.model_id != model.model_id {
        return Err(TargetMismatch);
    }
    if capabilities.is_empty() {
        return Err(Capability);
    }
    let all_axes: Vec<(AxisCapability, Vec<ValueCapability>)> = capabilities
        .axes()
        .filter_map(|a| {
            capabilities
                .values(a)
                .filter(|v| !v.is_empty())
                .map(|v| (a.clone(), sort_values(v)))
        })
        .collect();
    for (axis, values) in &all_axes {
        for name in once(axis.as_str())
            .chain(values.iter().map(|v| v.as_str()))
        {
            check_name(name)
                .map_err(|_| InvalidName(name.to_string()))?;
        }
    }
    let product_size = all_axes
        .iter()
        .fold(1usize, |p, (_, v)| p.saturating_mul(v.len()));
    let mut runner = Runner {
        backend,
        cfg: &cfg,
        seq: sequence_lengths(model.max_seq_len, cfg.seq_start, cfg.seq_factor),
        start,
        exhausted: false,
        counters: Counters::default(),
        entries: Vec::new(),
        log: Vec::new(),
    };
    if cfg.full_product {
        let all = product(&all_axes);
        runner.measure_group(&all, Full)?;
    } else {
        let (sep, core): (Vec<_>, Vec<_>) = all_axes
            .iter()
            .cloned()
            .partition(|(a, _)| cfg.separable_axes.contains(a));
        let mut candidates: Vec<Combination> = Vec::new();
        let mut seen: HashSet<Combination> = HashSet::new();
        for core_combo in product(&core) {
            let mut base = core_combo.clone();
            for (a, vals) in &sep {
                putCalibration(&mut base, a, &vals[0]);
            }
            let mut group = vec![base.clone()];
            for (a, vals) in &sep {
                for v in vals {
                    let mut c = base.clone();
                    putCalibration(&mut c, a, v);
                    if !group.contains(&c) {
                        group.push(c);
                    }
                }
            }
            if runner.out_of_budget() {
                runner.measure_group(&group, Axis)?;
                continue;
            }
            let outcomes = runner.measure_group(&group, Axis)?;
            let mut winners: Vec<(AxisCapability, Vec<ValueCapability>)> = Vec::new();
            let mut missing = false;
            for (a, vals) in &sep {
                let won = if vals.len() == 1 {
                    vals.clone()
                } else {
                    let mut points = Vec::new();
                    for v in vals {
                        let mut c = base.clone();
                        putCalibration(&mut c, a, v);
                        if let Some(pos) = group.iter().position(|g| *g == c) {
                            if let Measured { time, deviation, .. } = &outcomes[pos]
                            {
                                points.push((v.clone(), *time, *deviation));
                            }
                        }
                    }
                    pareto_winners(&points)
                };
                if won.is_empty() {
                    missing = true;
                    break;
                }
                winners.push((a.clone(), won));
            }
            if missing {
                runner
                    .log
                    .push(
                        format!(
                            "core combination skipped, axis without winner: {}",
                            describe(& core_combo)
                        ),
                    );
                continue;
            }
            let mut expanded = vec![core_combo.clone()];
            for (a, won) in &winners {
                let mut next = Vec::new();
                for c in &expanded {
                    for v in won {
                        let mut m = c.clone();
                        putCalibration(&mut m, a, v);
                        next.push(m);
                    }
                }
                expanded = next;
            }
            for c in expanded {
                if seen.insert(c.clone()) {
                    candidates.push(c);
                }
            }
        }
        if !candidates.is_empty() {
            runner.measure_group(&candidates, Verification)?;
        }
    }
    let (front, candidate_count) = build_front(&runner.entries, &mut runner.log);
    let mut counters = runner.counters.clone();
    for e in &runner.entries {
        match &e.outcome {
            Measured { stable, .. } => {
                counters.measured += 1;
                if *stable {
                    counters.stable += 1;
                } else {
                    counters.unstable += 1;
                }
            }
            Dominated => counters.dominated += 1,
            Discarded(_) => counters.discarded += 1,
            Skipped(_) => counters.skipped += 1,
        }
    }
    let exhausted = runner.out_of_budget();
    let elapsed = start.elapsed();
    Ok(CalibrationReport {
        target,
        entries: runner.entries,
        product_size,
        budget: BudgetStatus {
            limit: cfg.total_budget,
            elapsed,
            exhausted,
        },
        runtime: elapsed,
        summary: SummaryCalibration { front, candidate_count },
        counters,
        log: runner.log,
    })
}

pub(crate) fn build_front(
    entries: &[ReportEntry],
    log: &mut Vec<String>,
) -> (Vec<FrontPoint>, usize) {
    let mut points: Vec<FrontPoint> = Vec::new();
    let mut count = 0usize;
    for e in entries {
        if e.stage == Axis {
            continue;
        }
        count += 1;
        if let Measured { time, deviation, .. } = &e.outcome {
            points
                .push(FrontPoint {
                    combination: e.combination.clone(),
                    time: *time,
                    deviation: *deviation,
                });
        }
    }
    points
        .sort_by(|a, b| {
            a.time.cmp(&b.time).then_with(|| a.deviation.total_cmp(&b.deviation))
        });
    let mut front: Vec<FrontPoint> = Vec::new();
    for p in points {
        let keep = front.last().map_or(true, |l| p.deviation < l.deviation);
        log.push(
            format!(
                "{}: {} time={:?} deviation={}", if keep { "front" } else { "excluded" },
                describe(& p.combination), p.time, p.deviation
            ),
        );
        if keep {
            front.push(p);
        }
    }
    (front, count)
}

pub(crate) fn pareto_winners(points: &[(ValueCapability, Duration, f64)]) -> Vec<ValueCapability> {
    points
        .iter()
        .filter(|(_, t, d)| {
            !points.iter().any(|(_, t2, d2)| t2 <= t && d2 <= d && (t2 < t || d2 < d))
        })
        .map(|(v, _, _)| v.clone())
        .collect()
}

pub(crate) fn product(axes: &[(AxisCapability, Vec<ValueCapability>)]) -> Vec<Combination> {
    let mut cur = vec![Combination::new()];
    for (axis, values) in axes {
        let mut next = Vec::with_capacity(cur.len().saturating_mul(values.len()));
        for c in &cur {
            for v in values {
                let mut m = c.clone();
                putCalibration(&mut m, axis, v);
                next.push(m);
            }
        }
        cur = next;
    }
    cur
}
