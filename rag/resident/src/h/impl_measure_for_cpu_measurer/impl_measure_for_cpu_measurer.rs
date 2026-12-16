use crate::a::time_probe::TimeProbe::Interrupted;
use crate::a::time_probe::TimeProbe::Time;
use crate::e::measure_error::MeasureError::Compute;
use crate::e::measure_error::MeasureError::Config;
use crate::c::combination::Combination;
use crate::b::cpu_config::CpuConfig;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::a::deviation_config::DeviationConfig;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::gate_guard::GateGuard;
use crate::a::gate_measurement::GateMeasurement;
use crate::b::hooks::Hooks;
use crate::a::max_reps::MAX_REPS;
use crate::f::measure::Measure;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use crate::a::name::Name;
use crate::a::pending_tasks::PendingTasks;
use crate::a::reference_cache::ReferenceCache;
use crate::a::time_probe::TimeProbe;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::c::fp32_fn::fp32;
use crate::d::incompatible_measurement::incompatibleMeasurement;
use crate::g::judge_measurement::judge_measurement::judgeMeasurement;
use crate::c::operands::operands;
use crate::e::preflight::preflight;
use crate::b::sample_ns::sample_ns;
use crate::c::scoring_fn::scoring;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::From;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl Measure for CpuMeasurer {
    fn deviation(&self, combo: &Combination) -> Result<DeviationOutcome, MeasureError> {
        let _turn = self.gate.enter();
        let max_queries = self.workload.config().max_queries;
        let (n, ()) = match preflight(combo, max_queries, cpu_precision) {
            Ok(checked) => checked,
            Err(text) => return Ok(incompatibleMeasurement(text)),
        };
        let dev_cfg = self.cfg.common.deviation_config()?;
        let key = (combo.to_text(), n);
        let scores = self.warm_up(&key).and_then(|()| self.scan(n));
        judgeMeasurement(
            &self.workload,
            &self.references,
            &dev_cfg,
            n,
            scores.as_deref().map_err(|e| e.clone()),
        )
    }

    fn time_probe(&self, combo: &Combination) -> Result<TimeProbe, MeasureError> {
        let _turn = self.gate.enter();
        let max_queries = self.workload.config().max_queries;
        let (n, ()) = preflight(combo, max_queries, cpu_precision)
            .map_err(Config)?;
        let key = (combo.to_text(), n);
        self.warm_up(&key).map_err(Compute)?;
        if self.hooks.pending.productive_waiting() {
            return Ok(Interrupted);
        }
        let first = self.timed_pass(n)?;
        let window = self.cfg.common.window_ns as f64;
        let passes = if first > 0.0 {
            (window / first).ceil().clamp(1.0, f64::from(MAX_REPS)) as u32
        } else {
            MAX_REPS
        };
        let mut total = first;
        for _ in 1..passes {
            if self.hooks.pending.productive_waiting() {
                return Ok(Interrupted);
            }
            total += self.timed_pass(n)?;
        }
        Ok(Time(sample_ns(total, passes, n)))
    }
}

/// Only fp32 is supported by the cpu scorer.
fn cpu_precision(combo: &Combination) -> Result<(), String> {
    for axis in [scoring(), operands()] {
        if let Some(value) = combo.value(&axis) {
            if *value != fp32() {
                return Err(
                    format!(
                        "axis {axis}: value {value} is not supported by the cpu scorer (fp32 only)"
                    ),
                );
            }
        }
    }
    Ok(())
}
