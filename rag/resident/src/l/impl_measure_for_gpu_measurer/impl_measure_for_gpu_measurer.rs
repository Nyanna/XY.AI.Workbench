use crate::c::combination::Combination;
use crate::a::d_type_d::DTypeD;
use crate::a::deviation_config::DeviationConfig;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::gate_guard::GateGuard;
use crate::a::gate_measurement::GateMeasurement;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::b::hooks::Hooks;
use crate::f::measure::Measure;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use crate::a::pending_tasks::PendingTasks;
use crate::a::plan::Plan;
use crate::a::reference_cache::ReferenceCache;
use crate::a::time_probe::TimeProbe;
use crate::l::impl_measure_for_gpu_measurer::a::warm::Warm;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::e::gpu_dtype::gpu_dtype;
use crate::d::incompatible_measurement::incompatibleMeasurement;
use crate::g::judge_measurement::judge_measurement::judgeMeasurement;
use crate::e::preflight::preflight;
use crate::b::sample_ns::sample_ns;
use crate::e::measure_error::MeasureError::Config;
use crate::a::time_probe::TimeProbe::Time;
use std::clone::Clone;
use std::cmp::Ord;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl<const DIM: usize> Measure for GpuMeasurer<DIM> {
    fn deviation(&self, combo: &Combination) -> Result<DeviationOutcome, MeasureError> {
        let _turn = self.gate.enter();
        let max_queries = self.workload.config().max_queries;
        let (n, dtype) = match preflight(combo, max_queries, gpu_dtype) {
            Ok(checked) => checked,
            Err(text) => return Ok(incompatibleMeasurement(text)),
        };
        let dev_cfg = self.cfg.deviation_config()?;
        let scores = self
            .warm_up(dtype, n, false)
            .and_then(|_| self.execute(dtype, n))
            .map_err(|e| e.cause_text());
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
        let (n, dtype) = preflight(combo, max_queries, gpu_dtype)
            .map_err(Config)?;
        if let Warm::Interrupted = self.warm_up(dtype, n, true)? {
            return Ok(TimeProbe::Interrupted);
        }
        let key = (combo.to_text(), n);
        let plan = self.plan(&key, dtype)?;
        if self.hooks.pending.productive_waiting() {
            return Ok(TimeProbe::Interrupted);
        }
        self.flush()?;
        let mut total = 0.0;
        let mut done = 0u32;
        while done < plan.reps {
            if done > 0 && self.hooks.pending.productive_waiting() {
                return Ok(TimeProbe::Interrupted);
            }
            let group = plan.group_reps.min(plan.reps - done);
            for _ in 0..group {
                let mut start = 0u32;
                while start < self.docs {
                    let end = start.saturating_add(plan.slots_per_launch).min(self.docs);
                    total += self.timed_launch(dtype, n, start..end)?;
                    start = end;
                }
            }
            done += group;
        }
        Ok(Time(sample_ns(total, plan.reps, n)))
    }
}
