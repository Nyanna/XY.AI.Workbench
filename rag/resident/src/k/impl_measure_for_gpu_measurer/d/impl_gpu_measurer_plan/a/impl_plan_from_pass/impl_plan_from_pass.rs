use crate::a::max_reps::MAX_REPS;
use crate::k::impl_measure_for_gpu_measurer::d::impl_gpu_measurer_plan::a::impl_plan_from_pass::a::min_reps::MIN_REPS;
use crate::a::min_sample_ns::MIN_SAMPLE_NS;
use crate::a::plan::Plan;
use std::cmp::Ord;
use std::convert::From;

impl Plan {
    pub(crate) fn from_pass(
        t_pass_ns: f64,
        docs: u32,
        window_ns: u64,
        chunk_budget_ns: u64,
    ) -> Plan {
        let t = if t_pass_ns.is_finite() {
            t_pass_ns.max(MIN_SAMPLE_NS)
        } else {
            MIN_SAMPLE_NS
        };
        let chunk = chunk_budget_ns as f64;
        let reps = (window_ns as f64 / t)
            .ceil()
            .clamp(f64::from(MIN_REPS), f64::from(MAX_REPS)) as u32;
        let slots_per_launch = if t <= chunk {
            docs
        } else {
            ((f64::from(docs) * chunk / t).floor() as u32).clamp(1, docs)
        };
        let group_reps = ((chunk / t).floor() as u32).clamp(1, MAX_REPS);
        Plan {
            reps,
            slots_per_launch,
            group_reps,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_plan_from_pass.rs"]
mod tests;
